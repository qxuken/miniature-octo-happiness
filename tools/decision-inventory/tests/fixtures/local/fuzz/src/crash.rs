#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn write_and_sync_modes_choose_the_requested_failure() {
        for mode in 0..5 {
            let fault = fault_for(IoKind::Write, mode, 2);
            assert!(matches!(
                (mode, fault),
                (0, Fault::Error)
                    | (1, Fault::Short(0))
                    | (2, Fault::Short(3))
                    | (
                        3,
                        Fault::Tear {
                            prefix: 64,
                            durable: false
                        }
                    )
                    | (
                        4,
                        Fault::Tear {
                            prefix: 64,
                            durable: true
                        }
                    )
            ));
        }
        assert!(matches!(fault_for(IoKind::Read, 1, 0), Fault::Error));
        assert!(matches!(fault_for(IoKind::Sync, 0, 0), Fault::Error));
        assert!(matches!(
            fault_for(IoKind::Sync, 1, 0),
            Fault::SyncError(Crash::DropAll)
        ));
        assert!(matches!(
            fault_for(IoKind::Sync, 3, 0),
            Fault::SyncError(Crash::PersistAll)
        ));
    }
    #[test]
    fn the_first_pending_write_controls_the_metadata_prefix() {
        for (kind, arg, want) in [
            (0, 0, 0),
            (1, 0, 100),
            (2, 2, 0),
            (2, 3, 100),
            (3, 2, 64),
            (3, 4, 100),
            (3, 65, 0),
        ] {
            assert_eq!(surviving_prefix(power_loss(kind, arg), 100), want);
        }
    }
    #[test]
    fn both_barriers_and_each_failed_recovery_attempt_are_checked() {
        // Interrupt after the root barrier, then fail the first read,
        // witness write and witness sync on three consecutive reopens.
        let input = [2, 0, 0, 0, 14, 0, 0, 0, 0, 3, 1, 0, 0, 4, 1, 0, 0, 1, 41];
        let checks = v::collect(|| commit_crash(&input));
        checks.expect("sync,previous+2", 2);
        checks.expect("(write.kind,write.offset,write.len)", 2);
        checks.expect("matches!(Database::open_on(", 1);
        checks.expect("disk.trace().unwrap(),trace[..stop]", 3);
        checks.expect("db.begin().commit(),Ok(recovered+1)", 1);
    }
    #[test]
    fn incomplete_faults_return_before_setup() {
        for input in [&[0, 0, 0, 0][..], &[0, 0, 0, 0, 4, 0, 0, 0]] {
            let c = v::collect(|| commit_crash(input));
            c.absent("view.revision(),revision");
        }
        let clean = v::collect(|| commit_crash(&[0, 0, 0, 0, 0]));
        clean.expect("sync,previous+2", 2);
        clean.absent("matches!(Database::open_on(");
        clean.absent("disk.trace().unwrap(),trace[..stop]");
    }
}
