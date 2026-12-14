//! Record a direct test child without saving arguments or environment data.
use std::{
    fs::File,
    io::{self, Write},
    path::PathBuf,
    process::{Command, Output, Stdio},
};

pub fn launched(command: &Command, pid: u32) {
    if let Some(dir) = std::env::var_os("WDB_TEST_COVERAGE_LAUNCHES") {
        let mut file = File::create_new(PathBuf::from(dir).join(pid.to_string())).unwrap();
        file.write_all(command.get_program().as_encoded_bytes())
            .unwrap();
    }
}

pub trait Capture {
    fn captured(&mut self) -> io::Result<Output>;
    fn redirected(&mut self) -> io::Result<Output>;
}

impl Capture for Command {
    fn captured(&mut self) -> io::Result<Output> {
        self.stdout(Stdio::piped()).redirected()
    }

    fn redirected(&mut self) -> io::Result<Output> {
        let child = self.stdin(Stdio::null()).stderr(Stdio::piped()).spawn()?;
        let pid = child.id();
        let output = child.wait_with_output()?;
        launched(self, pid);
        Ok(output)
    }
}
