#[cfg(all(test, unix))]
mod tests_artifacts {
    use super::*;
    use crate::support::{Scratch, cmd, path};
    use std::os::unix::ffi::OsStringExt;
    #[test]
    fn malformed_trace_command_or_environment_creates_neither_stream() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "trace-encoding")?;
        let stdout = tmp.path().join("stdout");
        let stderr = tmp.path().join("stderr");
        let bad = OsString::from_vec(vec![0xff]);
        let command = cmd(["/bin/sh", "-c", "exit 0"]);
        for (argv, key, value, expected) in [
            (
                vec![bad.clone()],
                path("key"),
                path("value"),
                "UTF-8 trace command",
            ),
            (
                command.clone(),
                bad.clone(),
                path("value"),
                "UTF-8 env name",
            ),
            (command, path("key"), bad, "UTF-8 env value"),
        ] {
            let env = BTreeMap::from([(key, value)]);
            let err = run(&Request {
                argv: &argv,
                cwd: tmp.path(),
                env: &env,
                stdout: &stdout,
                stderr: &stderr,
                timeout: 5.,
                maximum: 128,
            })
            .unwrap_err();
            assert_eq!(err.to_string(), expected);
            assert!(!stdout.exists() && !stderr.exists());
        }
        Ok(())
    }
}
