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
    #[test]
    fn short_append_retries_before_the_first_barrier_and_publishes_both_records() {
        // Selectors 0..=2 designate barriers. Wrap past the end of the
        // calibrated trace to select its first actual append write.
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let db = open(&disk);
        disk.arm(usize::MAX, Fault::Error);
        assert_eq!(stage(&db, &[(1, Some(41))]).commit(), Ok(5));
        let trace = disk.trace().unwrap();
        assert_eq!(trace[1].kind, IoKind::Write);
        let at = u8::try_from(trace.len() + 1).unwrap();
        let c = v::collect(|| commit_crash(&[at, 2, 0, 0, 0, 1, 41]));
        c.expect("durable[..APPEND_START]==metadata", 1);
        c.expect("view.revision(),revision", 5);
    }

    #[test]
    fn failed_root_and_witness_barriers_check_exact_persisted_metadata() {
        for (at, power) in [(1, 0), (1, 1), (2, 1)] {
            let c = v::collect(|| commit_crash(&[at, 0, power, 0, 0, 1, 41]));
            c.expect("durable[..APPEND_START]==metadata", 1);
        }
    }

    #[test]
    fn cap_applies_only_to_the_requested_recovery_attempt() {
        // First fault is the first read on both attempts. Its I/O
        // result alone cannot distinguish which one used the cap.
        let caps = crate::transcript::collect(|| {
            commit_crash(&[2, 0, 0, 0, 24, 0, 0, 0, 0, 0, 0, 0, 0, 1, 41])
        });
        assert_eq!(
            caps.iter()
                .filter(|s| !s.starts_with("arm "))
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["capped", "default"]
        );
    }

    #[test]
    fn a_calibration_io_failure_must_not_choose_a_budget() {
        // Only the scratch copy used for cap discovery fails. The
        // scheduled first read on the recovery disk would otherwise
        // return Io as expected even if the cap were silently discarded.
        assert!(!FAIL_CALIBRATION.replace(true));
        let failure = std::panic::catch_unwind(|| {
            commit_crash(&[2, 0, 0, 0, 20, 0, 0, 0, 0, 1, 41]);
        });
        assert!(!FAIL_CALIBRATION.take());
        let message = failure.err().and_then(|e| e.downcast::<String>().ok());
        assert_eq!(
            message.as_deref().map(String::as_str),
            Some("unexpected budget calibration error: Io")
        );
    }
    #[test]
    fn a_failed_barrier_can_persist_writes_but_a_rejected_write_cannot() {
        assert_eq!(
            persisted_metadata(IoKind::Sync, Fault::Error, Crash::PersistAll),
            REGION
        );
        assert_eq!(
            persisted_metadata(IoKind::Write, Fault::Error, Crash::PersistAll),
            0
        );
        assert_eq!(
            persisted_metadata(
                IoKind::Sync,
                Fault::SyncError(Crash::PersistAll),
                Crash::DropAll
            ),
            REGION
        );
        assert_eq!(
            persisted_metadata(
                IoKind::Write,
                Fault::Tear {
                    prefix: 64,
                    durable: true
                },
                Crash::DropAll
            ),
            64
        );
    }

    #[test]
    fn each_recovery_fault_reaches_the_selected_disk_operation() {
        // Interrupt witness publication. The three write faults can report
        // the same error, so inspect the actual fault armed at that write.
        for (cut, mode, expected) in [
            (3, 0, "Error"),
            (3, 1, "Short(0)"),
            (3, 2, "Tear { prefix: 64, durable: false }"),
            (4, 1, "SyncError(DropAll)"),
        ] {
            let calls = crate::transcript::collect(|| {
                commit_crash(&[2, 0, 0, 0, 4, cut, mode, 0, 2, 1, 41])
            });
            assert_eq!(calls.len(), 3);
            assert_eq!(calls[1].splitn(3, ' ').nth(2), Some(expected));
            assert_eq!(calls[2], "default");
        }
    }
}

mod recorder {
    use super::*;
    pub(super) fn open_on(disk: SimulatedDisk, limits: Limits) -> weekend_db::Result<Database> {
        let result = Database::open_on(disk, limits);
        crate::transcript::record(|| {
            if limits.max_live_bytes < Limits::default().max_live_bytes {
                "capped".into()
            } else {
                "default".into()
            }
        });
        result
    }
}

use crate::transcript::ObservedDisk;

thread_local! {
    static FAIL_CALIBRATION: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

trait Calibration {
    fn via(&self, step: usize, fault: Fault);
}
impl Calibration for SimulatedDisk {
    fn via(&self, step: usize, fault: Fault) {
        self.arm(if FAIL_CALIBRATION.take() { 0 } else { step }, fault);
    }
}
