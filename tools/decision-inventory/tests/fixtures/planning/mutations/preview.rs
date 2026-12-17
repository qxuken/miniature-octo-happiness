#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn preview_requires_a_new_mutated_executable_and_preserves_source_bytes() {
        let tmp = Scratch::new(&std::env::temp_dir(), "preview-artifacts").unwrap();
        let root = tmp.path();
        let file = root.join("lib.rs");
        assert!(invalidate(&file).is_err());
        fs::write(&file, "source").unwrap();
        let before = SystemTime::now();
        invalidate(&file).unwrap();
        assert!(file.metadata().unwrap().modified().unwrap() > before);
        assert_eq!(fs::read(&file).unwrap(), b"source");
        let case: Case = serde_json::from_value(
            json!({"name":"probe","file":"src/lib.rs","old":"A","new":"B",
            "test":"probe","target":"--lib","occurrence":1,"package":"weekend-db"}),
        )
        .unwrap();
        let row = |fresh| {
            format!(
                "{}\n{}\n",
                json!({"reason":"compiler-artifact","executable":"/build/core","fresh":fresh,
            "target":{"kind":["lib"],"name":"weekend_db"},"profile":{"test":true}}),
                json!({"reason":"build-finished","success":true})
            )
        };
        let mut seen = BTreeSet::new();
        let log = root.join("case.stdout.log");
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).is_err());
        fs::write(&log, row(false)).unwrap();
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).unwrap());
        assert!(rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
        fs::write(&log, row(true)).unwrap();
        assert!(rebuilt(root, "case", &case, Builds::Baseline(&mut seen)).unwrap());
        assert!(!rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
        fs::write(&log, "invalid").unwrap();
        assert!(!rebuilt(root, "case", &case, Builds::Mutant(&seen)).unwrap());
    }
    #[test]
    fn list_only_preview_rechecks_draft_line_and_registry_source() {
        let tmp = Scratch::new(&std::env::temp_dir(), "preview-list").unwrap();
        let root = tmp.path();
        let runner = Run::new(root.to_owned());
        fs::create_dir(root.join("src")).unwrap();
        let source = "self.max_depth == 0\nother\nother\n";
        let src = root.join("src/memory.rs");
        fs::write(&src, source).unwrap();
        let draft = root.join("draft.toml");
        let options = |draft| Options {
            list: true,
            draft,
            // Listing ignores output. An accidental campaign must stop
            // at the occupied path before starting a nested build.
            output: Some(src.clone()),
            cold: false,
            prefixes: vec!["memory-depth-zero".into()],
        };
        assert!(run(&runner, options(None)).is_ok());
        let draft_options = || Options {
            prefixes: vec![],
            ..options(Some(draft.clone()))
        };
        for (name, like, line, ok) in [
            ("local", "memory-depth-zero", 3, true),
            ("local", "memory-depth-zero", 1, false),
            ("memory-depth-zero", "memory-depth-zero", 3, false),
            ("local", "not-a-template", 3, false),
        ] {
            fs::write(
                &draft,
                format!("[{name}]\nlike='{like}'\nold='other'\nnew='value'\nline={line}"),
            )
            .unwrap();
            assert_eq!(run(&runner, draft_options()).is_ok(), ok);
        }
        assert_eq!(fs::read_to_string(src).unwrap(), source);
        assert!(runner.commands.is_empty());
    }
    #[test]
    fn incremental_preview_distinguishes_survival_and_restores_source() {
        let tmp = Scratch::new(&std::env::temp_dir(), "tiny-preview").unwrap();
        let runner = super::super::tests_planning::tiny_project(tmp.path(), false);
        let src = runner.root.join("src/memory.rs");
        let original = fs::read(&src).unwrap();
        let draft = tmp.path().join("draft.toml");
        fs::write(&draft,"[equivalent]\nlike='memory-depth-zero'\nold='self.max_depth == 0'\nnew='0 == self.max_depth'\n").unwrap();
        for (i, detected) in [true, false].into_iter().enumerate() {
            let output = tmp.path().join(format!("preview{i}"));
            let result = run(
                &runner,
                Options {
                    prefixes: if detected {
                        vec!["memory-depth-zero".into()]
                    } else {
                        vec![]
                    },
                    output: Some(output.clone()),
                    cold: false,
                    list: false,
                    draft: (!detected).then(|| draft.clone()),
                },
            );
            assert_eq!(result.is_ok(), detected, "{result:?}");
            let report: Value =
                serde_json::from_slice(&fs::read(output.join("evidence.json")).unwrap()).unwrap();
            assert_eq!(report["profile"], "preview");
            assert_eq!(
                report["preview_build"],
                if detected { "initial" } else { "warm" }
            );
            assert_eq!(report["passed"], detected);
            assert_eq!(report["results"][0]["caught"], detected);
            assert_eq!(fs::read(&src).unwrap(), original);
            assert!(!output.join("source").exists());
            assert!(
                !runner
                    .root
                    .join("target/debug/xtask-preview-v1/active")
                    .exists()
            );
        }
    }
}
