#[cfg(test)]
mod tests_local {
    use super::*;
    // Supply private input and output endpoints while exercising the
    // real decoder, file descriptor duplication, encoder and flush.
    thread_local! {
        static INPUT:std::cell::RefCell<Vec<u8>>=const{std::cell::RefCell::new(vec![])};
        static OUTPUT:std::cell::RefCell<Option<File>>=const{std::cell::RefCell::new(None)};
    }
    pub(super) fn input_stream() -> std::io::Cursor<Vec<u8>> {
        std::io::Cursor::new(INPUT.take())
    }
    pub(super) fn fixture_output() -> File {
        OUTPUT.take().expect("missing transcript sink")
    }
    pub(super) fn sim(req: &Request) -> Result<Report> {
        ensure!(req.argv == ["fixture"], "invalid command");
        assert_eq!(req.timeout_seconds, 3.);
        assert_eq!(req.maximum_bytes, 64);
        Ok(Report {
            pid: Some(17),
            returncode: Some(0),
            cleanup_verified: true,
            ..Default::default()
        })
    }
    pub(super) fn offline_table() -> Result<BTreeMap<i32, Identity>> {
        Ok(BTreeMap::from([(
            17,
            Identity {
                pid: 17,
                parent: 3,
                group: 17,
                start: "11".into(),
                state: "S".into(),
            },
        )]))
    }
    #[test]
    fn offline_cli_checks_input_errors_and_serializes_each_response() -> Result<()> {
        let tmp = crate::support::Scratch::new(&std::env::temp_dir(), "cli-response")?;
        let data = |arg: &str| {
            serde_json::to_vec(&serde_json::json!({"argv":[arg],"timeout_seconds":3,"maximum_bytes":64,"stdout":"out","stderr":"err"})).unwrap()
        };
        INPUT.replace(b"{".to_vec());
        assert!(cli().unwrap_err().is::<serde_json::Error>());
        INPUT.replace(data("other"));
        assert_eq!(cli().unwrap_err().to_string(), "invalid command");
        for (name, action) in [("command", cli as fn() -> Result<()>), ("table", table_cli)] {
            let path = tmp.path().join(name);
            OUTPUT.replace(Some(File::create(&path)?));
            if name == "command" {
                INPUT.replace(data("fixture"));
            }
            action()?;
            let result: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
            if name == "command" {
                assert_eq!(result["pid"], 17);
                assert_eq!(result["returncode"], 0);
                assert_eq!(result["cleanup_verified"], true);
            } else {
                assert_eq!(
                    result,
                    serde_json::json!({"17":{"pid":17,"parent":3,"group":17,"start":"11","state":"S"}})
                );
            }
        }
        Ok(())
    }

    // Never invoke the supervisor or signal a process. Vary one piece of
    // evidence at a time, keeping the other requirements satisfied.
    #[test]
    fn classification_requires_the_matching_exit_and_complete_retirement() {
        for kind in 0..3 {
            for changed in 0..8 {
                let mut r = Report {
                    cleanup_verified: true,
                    stopped: kind == 2,
                    returncode: Some([0, 7, -libc::SIGKILL][kind]),
                    failure: (kind == 1).then(|| "child exit Some(7)".into()),
                    ..Default::default()
                };
                match changed {
                    0 => {}
                    1 => r.returncode = None,
                    2 => r.failure = Some("different".into()),
                    3 => r.cleanup_failure = Some("incomplete".into()),
                    4 => r.cleanup_verified = false,
                    5 => r.timed_out = true,
                    6 => r.cancelled = true,
                    7 => r.stopped = !r.stopped,
                    _ => unreachable!(),
                }
                assert_eq!(r.success(), kind == 0 && changed == 0);
                assert_eq!(r.exited_with_error(7), kind == 1 && changed == 0);
                assert_eq!(r.stopped_cleanly(), kind == 2 && changed == 0);
            }
        }
        let report = Report {
            returncode: Some(0),
            cleanup_verified: true,
            failure: Some("child exit Some(0)".into()),
            ..Default::default()
        };
        assert!(!report.exited_with_error(0));
    }
}

#[cfg(unix)]
use tests_local::{fixture_output, input_stream, offline_table, sim};
