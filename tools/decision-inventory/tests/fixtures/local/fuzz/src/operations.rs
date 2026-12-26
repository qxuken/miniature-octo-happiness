#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn cancelling_edits_restore_the_canonical_stream_and_truncation_rejects_it() {
        // Cancel a header edit. Omitting either edit invalidates the stream.
        for input in [&[1, 0, 0, 1, 0, 0, 1][..], &[4, 0, 0, 1, 0, 0, 1], &[2]] {
            let c = v::collect(|| logical_import_export(input));
            c.expect("logical(destination.clone()),bytes", 1);
            c.expect("retained.revision()", 1);
            c.absent("destination.durable_image().unwrap().is_empty()");
        }
        for input in [&[2, 8][..], &[1, 0, 0, 1], &[0, 1]] {
            let c = v::collect(|| logical_import_export(input));
            c.expect("destination.durable_image().unwrap().is_empty()", 1);
            c.absent("retained.revision()");
        }
    }
    #[test]
    fn backup_rechecks_durable_contents_after_success_and_rejects_early_failures() {
        let success = v::collect(|| backup_restore(&[255, 0, 1, 0]));
        success.expect("reopened.is_ok()", 1);
        success.expect("logical(destination),logical(source)", 1);
        success.expect("retained.revision()", 1);
        for mode in 0..3 {
            let failed = v::collect(|| backup_restore(&[0, mode, 0, 0]));
            failed.absent("reopened.is_ok()");
            failed.absent("logical(destination),logical(source)");
            failed.expect("source.durable_image().unwrap(),before", 1);
        }
    }
    #[test]
    fn partial_headers_return_before_source_admission() {
        let partial = v::collect(|| {
            logical_import_export(&[]);
            backup_restore(&[0, 1, 2]);
            bytestore_contract(&[1]);
        });
        partial.absent("source.durable_image()");
        let complete = v::collect(|| bytestore_contract(&[1, 1]));
        complete.expect("source.durable_image()", 1);
        complete.expect("retained.revision()", 1);
    }

    #[test]
    fn replacing_identity_changes_only_the_stream_specific_checks() {
        // The identity starts after the eight-byte magic and version.
        // Repairing its CRC gives a valid but different logical stream.
        let changed = v::collect(|| logical_import_export(&[4, 16, 0, 1]));
        changed.expect("logical(destination.clone()),bytes", 1);
        changed.absent("retained.revision()");
        let invalid = v::collect(|| logical_import_export(&[1, 16, 0, 1]));
        invalid.expect("destination.durable_image().unwrap().is_empty()", 1);
        invalid.absent("logical(destination.clone()),bytes");
    }

    #[test]
    fn short_progress_ends_after_sixty_four_requests_in_each_direction() {
        let mut adapter = Progress {
            disk: disk(),
            read: 2,
            write: 3,
            reads: 0,
            writes: 0,
        };
        let mut output = [0; 8];
        adapter.lock().unwrap();
        for _ in 0..64 {
            assert_eq!(adapter.read(0, &mut output), Ok(2));
            assert_eq!(adapter.write(0, b"abcdefgh"), Ok(3));
        }
        assert_eq!(adapter.write(0, b"abcdefgh"), Ok(8));
        assert_eq!(adapter.read(0, &mut output), Ok(8));
        assert_eq!(&output, b"abcdefgh");
        adapter.unlock();
    }

    #[test]
    fn backup_selects_the_fault_then_power_policy_then_recovery_failure() {
        for (mode, fault) in [(0, "Error"), (1, "Short(0)"), (2, "SyncError(PersistAll)")] {
            for (power, policy) in [(0, "DropAll"), (1, "PersistAll")] {
                let calls = crate::transcript::collect(|| backup_restore(&[3, mode, power, 7]));
                assert_eq!(
                    calls,
                    [
                        format!("arm 3 {fault}"),
                        format!("crash {policy}"),
                        "arm 7 Error".to_owned()
                    ]
                );
            }
        }
    }
}
use crate::transcript::ObservedDisk;
