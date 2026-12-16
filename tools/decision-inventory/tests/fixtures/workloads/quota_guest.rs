#[cfg(test)]
mod tests_workloads {
    use super::*;

    #[test]
    fn partial_final_block_is_bounded_and_create_never_replaces() {
        let scratch = crate::support::Scratch::new(&std::env::temp_dir(), "guest-write").unwrap();
        let path = scratch.path().join("ballast");
        let mut file = output(&path).unwrap();
        assert_eq!(fill(&mut file, 0).unwrap(), (0, None));
        assert_eq!(fill(&mut file, 65539).unwrap(), (65539, None));
        assert_eq!(std::fs::read(&path).unwrap(), vec![0x5a; 65539]);
        assert_eq!(
            output(&path).unwrap_err().kind(),
            io::ErrorKind::AlreadyExists
        );
        assert_eq!(file.metadata().unwrap().len(), 65539);
    }

    #[test]
    fn guest_status_requires_consistent_numeric_identifiers() {
        let report = "Uid: 42 42 42 42\nGid: 42 42 42 42\nGroups:\nNoNewPrivs: 1\nCapInh: 0\nCapPrm: 0\nCapEff: 0\nCapBnd: 0\nCapAmb: 0\n";
        assert_eq!(identity(report, 42).unwrap(), quota_oracle::identity(42));
        for invalid in [
            report.replace("Uid: 42", "Uid: 41"),
            report.replace("Gid: 42", "Gid: x"),
            report.replace("CapAmb: 0", "CapAmb: 1"),
            report.replace("Groups:", "Groups: 42"),
        ] {
            assert!(identity(&invalid, 42).is_err());
        }
    }
}
