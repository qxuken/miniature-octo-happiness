#[cfg(test)]
mod tests_local {
    use super::*;
    #[test]
    fn each_reopen_rechecks_current_and_all_retained_rows() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut model = Model::fixture();
        let commands = [[2, 0, 0], [2, 0, 0], [5, 0, 0], [3, 0, 2], [5, 0, 0]];
        let c = v::collect(|| {
            let (db, _) = program(open(&disk), disk, &mut model, commands.as_flattened());
            assert_eq!(db.retained_ids().unwrap(), [1, 3]);
        });
        c.expect("rows,self.rows", 3 + 4 + 4 + 3 + 3);
        c.expect("db.retained_ids()", commands.len());
    }

    #[test]
    fn deleting_and_releasing_are_checked_before_and_after_compaction() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut model = Model::fixture();
        let commands = [
            [0, 2, 7],
            [2, 0, 0],
            [1, 1, 0],
            [3, 0, 1],
            [3, 0, 1],
            [4, 0, 0],
            [6, 0, 0],
            [5, 0, 0],
        ];
        let checks = v::collect(|| {
            let (db, _) = program(open(&disk), disk, &mut model, commands.as_flattened());
            let c = db.collection_id(1);
            let current = db.snapshot();
            assert_eq!(current.revision(), 9);
            assert_eq!(current.scan(c).unwrap().len(), 2);
            assert!(current.get(c, &[1]).unwrap().is_none());
            assert_eq!(current.get(c, &[2]).unwrap().unwrap().as_i64(), Ok(7));
            assert_eq!(db.retained_ids().unwrap(), [2]);
            let retained = db.retained_snapshot(2).unwrap();
            assert_eq!(retained.scan(c).unwrap().len(), 3);
            assert_eq!(retained.get(c, &[1]).unwrap().unwrap().as_i64(), Ok(12));
        });
        checks.expect("db.release_retained(id)", 2);
        checks.expect("disk.durable_image()", 1);
        checks.expect("db.retained_ids()", commands.len());
    }
    #[test]
    fn compaction_short_write_and_sync_failure_leave_the_source_live() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut db = open(&disk);
        let target = SimulatedDisk::new().unwrap();
        db.compact_to(target.clone()).unwrap();
        let trace = target.trace().unwrap();
        let step =
            |kind| u8::try_from(trace.iter().position(|io| io.kind == kind).unwrap()).unwrap();
        let write = step(IoKind::Write);
        let sync = step(IoKind::Sync);
        let progress = v::collect(|| retention_compact_crash(&[write, 1, 0]));
        progress.expect("result.is_ok()", 1);
        progress.expect("!db.requires_recovery()", 1);
        // Check the current and retained roots on the source and copy.
        // Reopening the source also checks the newly retained root.
        progress.expect("rows,self.rows", 2 + 2 + 3);
        for at in [write, sync] {
            let failed = v::collect(|| retention_compact_crash(&[at, 0, 0]));
            failed.expect("matches!(result,Err(Error::Io", 1);
            failed.expect("disk.durable_image().unwrap(),source", 1);
            failed.expect("retained,model.next_id", 1);
            if at == write {
                failed.expect("result.is_err()", 1);
                failed.expect("matches!(error,Error::Corrupt|Error::UnsupportedFormat)", 1);
            }
        }
        let sync_error = v::collect(|| retention_compact_crash(&[sync, 1, 0]));
        sync_error.expect("matches!(result,Err(Error::Io", 1);
        sync_error.expect("retained,model.next_id", 1);
    }
    #[test]
    fn image_programs_check_the_head_after_witness_repair_or_reject_before_writes() {
        for mode in 0..3 {
            let checks = v::collect(|| image_and_ops(&[mode, 2, 0, 0, 4, 0, 0]));
            checks.expect("db.retained_ids()", 4);
            checks.expect("rows,self.rows", 12);
        }
        for mode in [3, 4] {
            let checks = v::collect(|| image_and_ops(&[mode, 2, 0, 0, 4, 0, 0]));
            checks.expect("db.retained_ids()", 1);
            checks.expect("disk.durable_image().unwrap(),image", 1);
        }
        let short = v::collect(|| {
            retention_compact_crash(&[1, 2]);
            image_and_ops(&[]);
        });
        short.absent("db.retained_ids()");
    }

    #[test]
    fn copy_faults_and_crash_policies_remain_distinct_when_the_copy_is_invalid() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut db = open(&disk);
        let target = SimulatedDisk::new().unwrap();
        db.compact_to(target.clone()).unwrap();
        let trace = target.trace().unwrap();
        let step =
            |kind| u8::try_from(trace.iter().position(|io| io.kind == kind).unwrap()).unwrap();
        let write = step(IoKind::Write);
        let sync = step(IoKind::Sync);
        for (at, mode, power, fault, policy) in [
            (write, 0, 0, "Error", "DropAll"),
            (write, 1, 1, "Short(1)", "PersistAll"),
            (
                write,
                2,
                7,
                "Tear { prefix: 7, durable: false }",
                "PersistAll",
            ),
            (write, 3, 8, "Tear { prefix: 8, durable: true }", "DropAll"),
            (sync, 0, 0, "Error", "DropAll"),
            (sync, 1, 0, "SyncError(PersistAll)", "DropAll"),
        ] {
            let calls = crate::transcript::collect(|| retention_compact_crash(&[at, mode, power]));
            assert_eq!(
                calls,
                [format!("arm {at} {fault}"), format!("crash {policy}")]
            );
        }
    }
    #[test]
    fn each_history_reopen_receives_the_exact_edit() {
        let base = fixture_image();
        let mut missing_witness = base.to_vec();
        missing_witness[3 * REGION..4 * REGION].fill(0);
        let mut damaged = base.to_vec();
        damaged[base.len() - REGION + 64] ^= 1;
        for (mode, expected) in [
            (0, base.to_vec()),
            (1, [base, &[1]].concat()),
            (2, missing_witness),
            (3, base[..base.len() - 1].to_vec()),
            (4, damaged),
        ] {
            crate::image_oracle::expect(expected, || image_and_ops(&[mode]));
        }
    }
    #[test]
    fn compaction_input_distinguishes_short_reads_from_read_errors() {
        let disk = SimulatedDisk::from_image(fixture_image()).unwrap();
        let mut db = open(&disk);
        let clean = SimulatedDisk::new().unwrap();
        db.compact_to(clean.clone()).unwrap();
        let trace = clean.trace().unwrap();
        let at = u8::try_from(trace.iter().position(|e| e.kind == IoKind::Read).unwrap()).unwrap();
        for (mode, fault) in [(0, "Error"), (1, "Short(1)")] {
            let calls = crate::transcript::collect(|| retention_compact_crash(&[at, mode, 0]));
            assert_eq!(calls, [format!("arm {at} {fault}"), "crash DropAll".into()]);
        }
    }
}
use crate::transcript::ObservedDisk;

mod supplied_disk {
    use super::*;
    pub(super) fn from_image(input: &[u8]) -> weekend_db::Result<SimulatedDisk> {
        let result = SimulatedDisk::from_image(input);
        crate::image_oracle::observed(input);
        result
    }
}
