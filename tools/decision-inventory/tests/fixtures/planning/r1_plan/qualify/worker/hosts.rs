#[cfg(test)]
mod tests_planning {
    use super::super::tests_planning::{Pair, platform_pair};
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn replay_separates_unix_audits_from_outside_scope_jobs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "two-hosts")?;
        let src = tmp.path().join("source");
        let input = tmp.path().join("inputs");
        let (files, revision, pins) = platform_pair(&src, &input, Pair::Local)?;
        let run = Run::new(src);
        let opts = Options {
            candidate: Candidate {
                revision,
                base: None,
            },
            plan: PathBuf::new(),
            plan_sha256: digest(&files[MANIFEST]),
            input,
            mac_sha256: pins["mac"].clone(),
            linux_sha256: pins["linux"].clone(),
            output: tmp.path().join("replay"),
        };
        let mut c = Campaign::new_private(&run, &opts.output, "synthetic pair")?;
        let result = replay(&mut c, &opts, &files);
        assert!(result.is_ok());
        let proof = &c.evidence["replay"];
        assert_eq!(proof["mac"]["audit_sha256"], pins["mac"]);
        assert_eq!(proof["linux"]["audit_sha256"], pins["linux"]);
        assert_eq!(
            proof["outside_scope"],
            json!({"jobs":[{"os":"windows-latest","profile":"release","shard":1}],"windows_publication_required":true,"coverage_required":false})
        );
        fs::write(opts.input.join("linux/audited.json"), "changed")?;
        let mut second = Campaign::new_private(&run, &tmp.path().join("changed"), "changed audit")?;
        assert_eq!(
            replay(&mut second, &opts, &files)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("linux audit pin mismatch")
        );
        assert!(second.evidence["replay"].is_null());
        Ok(())
    }

    #[test]
    fn archived_unix_audits_cover_both_profiles_of_each_host() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "archived-hosts")?;
        let src = tmp.path().join("source");
        let input = tmp.path().join("inputs");
        let plan = tmp.path().join("plan");
        let output = tmp.path().join("proof");
        let (files, revision, pins) = platform_pair(&src, &input, Pair::Archived)?;
        super::super::super::save(&plan, &files)?;
        let opts = Options {
            candidate: Candidate {
                revision: revision.clone(),
                base: None,
            },
            plan,
            plan_sha256: digest(&files[MANIFEST]),
            input,
            mac_sha256: pins["mac"].clone(),
            linux_sha256: pins["linux"].clone(),
            output: output.clone(),
        };
        let result = verify_hosts(&Run::new(src), opts);
        assert_eq!(result.err().map(|e| format!("{e:#}")), None);
        let proof: Value = serde_json::from_slice(&fs::read(output.join("evidence.json"))?)?;
        assert_eq!(proof["passed"], true);
        let replay = &proof["replay"];
        assert_eq!(replay["revision"], revision);
        for (name, host) in [("mac", "macos-latest"), ("linux", "ubuntu-latest")] {
            assert_eq!(replay[name]["audit_sha256"], pins[name]);
            let verified = &replay[name]["verified"];
            assert_eq!(verified.as_object().unwrap().len(), 2);
            for profile in ["debug", "release"] {
                assert_eq!(verified[format!("{host}-0-{profile}")]["attempt"], 1);
            }
        }
        Ok(())
    }
}
