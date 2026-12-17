#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

    // Both endpoints are finite shell transcripts. The private PATH contains
    // only the callback transcript, and neither endpoint opens a socket.
    fn scripts(root: &Path) -> Result<Run> {
        let peer = root.join("peer");
        fs::write(
            &peer,
            r#"#!/bin/sh
set -eu
test "$1" = run
test "$4" = 0123456789abcdef0123456789abcdef
test "$9" = --no-push
case "$3:$5:$6" in
    a:0.0.0.0:31001:127.0.0.1:31002) rev=81; count=20 ;;
    b:0.0.0.0:31002:192.0.2.12:31001) rev=93; count=42 ;;
    *) exit 2 ;;
esac
echo "ready $5"
left=14
while test "$left" -gt 0 && IFS= read -r command; do
    left=$((left-1))
    case "$command" in
        show) echo "state $rev 7 [50] [9] [2, 3]" ;;
        peer) count=$((count+1)); echo "peer $count ack 7" ;;
        quit) exit 0 ;;
        *) exit 3 ;;
    esac
done
exit 4
"#,
        )?;
        let callback = root.join("docker");
        fs::write(
            &callback,
            r#"#!/bin/sh
set -eu
case "$*" in
    "exec mock getent ahostsv4 host.docker.internal") echo '192.0.2.12 STREAM host.docker.internal' ;;
    "exec -i mock /data/build/release/study-peer run "*)
        shift 4
        exec "$HERE/peer" "$@" ;;
    *) exit 5 ;;
esac
"#,
        )?;
        for script in [peer, callback] {
            fs::set_permissions(script, fs::Permissions::from_mode(0o700))?;
        }
        let mut ctx = Run::new(root.into());
        ctx.env = [(path("HERE"), path(root)), (path("PATH"), path(root))].into();
        Ok(ctx)
    }

    #[test]
    fn covering_acknowledgments_require_two_more_replies_from_each_stable_peer() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "study-cover")?;
        let root = tmp.path();
        let ctx = scripts(root)?;
        let mut campaign = Campaign::detached(&ctx, &root.join("trace"), "scripted peers")?;
        let topology = Topology {
            container: "mock",
            volume: "unused",
            image: "unused",
            source: root,
            registry: root,
            binary: &root.join("peer"),
            mac_port: 31001,
            linux_port: 31002,
        };
        let mut peers = topology.peers(&mut campaign, 3)?;
        let expected = (7, 50, 9, vec![2, 3]);
        let result = converge(&mut peers, &expected);
        assert!(result.is_ok(), "{result:?}");
        let (stable, counts) = result?;
        assert_eq!(counts, [23, 45]);
        assert_eq!(stable.each_ref().map(|s| s.revision), [81, 93]);
        assert!(stable.iter().all(|s| s.matches(&expected)));
        for peer in peers {
            peer.close(&mut campaign, Exit::Graceful)?;
        }
        let evidence = crate::delivery::read_json(&campaign.output.join("evidence.json"))?;
        for label in ["mac-peer-3", "linux-peer-3"] {
            assert_eq!(evidence["peer_exits"][label]["returncode"], 0);
            assert_eq!(evidence["peer_exits"][label]["cleanup_verified"], true);
            let argv = evidence["peer_commands"][label].as_array().unwrap();
            assert_eq!(argv.last().unwrap(), "--no-push");
            assert!(argv.iter().any(|arg| arg == COLLECTION));
        }
        Ok(())
    }

    #[test]
    fn readiness_and_pause_reject_invalid_or_missing_replies() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "study-parse")?;
        let ctx = Run::new(tmp.path().into());
        let mut campaign = Campaign::detached(&ctx, &tmp.path().join("logs"), "scripted peer")?;
        let mut start =
            |label, body| Peer::start(&mut campaign, cmd(["/bin/sh", "-c", body]), label, 3001);
        for (label, reply, message) in [
            (
                "wrong",
                "echo ready 127.0.0.1:3002",
                "readiness port mismatch",
            ),
            ("empty", "echo pending", "did not report readiness"),
        ] {
            let err = start(label, reply)
                .err()
                .context("accepted invalid readiness")?;
            assert!(err.to_string().contains(message), "{err}");
        }
        // Two acknowledgments advance, then a malformed reply interrupts
        // the pause. The controller must propagate the parse error promptly.
        let body = r#"echo ready 127.0.0.1:3001
for n in 1 2 bad; do
    read -r line && test "$line" = peer || exit 9
    echo "peer $n idle"
done
read -r line && test "$line" = quit
"#;
        let mut peers = [start("first", body)?, start("second", body)?];
        assert_eq!(
            paused(&mut peers).unwrap_err().to_string(),
            "invalid peer count"
        );
        assert_eq!(
            peers[1].ack().unwrap_err().to_string(),
            "invalid peer count"
        );
        for peer in peers {
            peer.close(&mut campaign, Exit::Graceful)?;
        }
        Ok(())
    }
}
