#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn probe_labels_identify_the_requested_instrumentation() {
        assert_eq!(Probe::Growth.name(), "growth");
        assert_eq!(Probe::Cache.name(), "cache");
    }

    #[test]
    fn cache_report_emits_every_counter_and_all_four_index_measurements() {
        let source = include_str!("../../src/storage/codec.rs").to_owned();
        let result = cache_text(source);
        assert!(result.is_ok(), "{result:?}");
        let report = result.unwrap();
        for counter in [
            "VALUE_REBUILD_ENTRIES",
            "DATA_SORT_ENTRIES",
            "DATA_COMPARES",
            "DATA_SHIFTED",
        ] {
            assert_eq!(
                report
                    .matches(&format!("CACHE_{counter}.fetch_add("))
                    .count(),
                1
            );
        }
        assert!(report.contains("CACHE_WORK value_clones={} data_clones={} value_rebuild_entries={} data_sort_entries={} data_compares={} value_slots_copied={} data_positions_copied={} data_shifted={}"));
        assert_eq!(report.matches("static CACHE_").count(), 8);
    }

    #[test]
    fn measurement_records_include_even_the_second_field() {
        let fields = ["seq", "size"];
        let rows = measurements("G seq=1 size=7", "G", &fields, &[]);
        assert_eq!(
            rows.ok(),
            Some(vec![BTreeMap::from([("seq", 1), ("size", 7)])])
        );
        let invalid = measurements("G seq=1 size=?", "G", &fields, &[]);
        assert_eq!(
            invalid.err().map(|e| e.to_string()).as_deref(),
            Some("malformed measurement field: size")
        );
    }

    #[test]
    fn comparison_ignores_only_the_terminal_report() {
        let row = json!({"phase":"commit","revision":5,"seq":4,"changed":true,"roots":2,"digests":[3],"live_bytes":80,"file_bytes":128});
        let reference = json!({"rows":[row,row,{"total":2}]});
        let mut measured = reference.clone();
        measured["rows"][2]["total"] = json!(5);
        assert!(compare_runs(&measured, &reference).is_ok());
        for index in [0, 1] {
            let mut changed = measured.clone();
            changed["rows"][index]["digests"] = json!([4]);
            let result = compare_runs(&changed, &reference);
            assert_eq!(
                result.err().map(|e| e.to_string()).as_deref(),
                Some("instrumentation changed state/layout: digests")
            );
        }
    }
}
