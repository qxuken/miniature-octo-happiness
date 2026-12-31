#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;
    #[test]
    fn failed_cache_creation_never_falls_through_to_reuse() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "lease-create")?;
        let root = tmp.path();
        for fault in ["target", "active"] {
            let result = cache::acquire(root, fault);
            let kind = result
                .err()
                .and_then(|e| e.downcast::<std::io::Error>().ok())
                .map(|e| e.kind());
            assert_eq!(kind, Some(std::io::ErrorKind::PermissionDenied), "{fault}");
            assert!(!root.join("target/debug/xtask-preview-v1/active").exists());
        }
        Ok(())
    }

    #[test]
    fn only_a_missing_build_and_missing_stamp_permit_a_new_cache() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "lease-metadata")?;
        let root = tmp.path();
        for fault in ["device", "build", "ready"] {
            assert!(matches!(cache::acquire(root, fault), Ok(None)), "{fault}");
            assert!(!root.join("target/debug/xtask-preview-v1/active").exists());
        }
        let result = cache::acquire(root, "");
        assert!(matches!(&result, Ok(Some(c)) if !c.reused()));
        result?.unwrap().release()?;
        Ok(())
    }

    #[test]
    fn cached_preview_refreshes_every_backdated_source() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "cached-sources")?;
        let root = tmp.path();
        let lease = Cache::acquire(root, root)?.context("initial lease")?;
        fs::create_dir(lease.build())?;
        let ready = lease.dir.join("ready");
        lease.release()?;
        let stamp = SystemTime::UNIX_EPOCH + Duration::from_secs(60);
        fs::File::open(&ready)?.set_modified(stamp)?;
        let slot = Cache::acquire(root, root)?.context("reuse")?;
        assert!(slot.reused());
        let input = root.join("input");
        fs::create_dir(&input)?;
        let hashes = json!({"lib.rs":"a","tests.rs":"b"});
        for file in hashes.as_object().unwrap().keys() {
            fs::write(input.join(file), file)?;
            fs::File::open(input.join(file))?.set_modified(SystemTime::UNIX_EPOCH)?;
        }
        slot.prepare(&input, &hashes)?;
        for file in hashes.as_object().unwrap().keys() {
            let path = slot.source().join(file);
            assert!(path.metadata()?.modified()? > stamp);
            assert_eq!(fs::read_to_string(path)?, *file);
        }
        slot.release()?;
        Ok(())
    }

    #[test]
    fn draft_overrides_preserve_the_binary_and_change_only_the_named_test() -> Result<()> {
        let case = inventory()?
            .cases
            .into_iter()
            .find(|c| c.name == "memory-depth-zero")
            .unwrap();
        let draft = Draft {
            like: case.name.clone(),
            old: case.old.clone(),
            new: case.new.clone(),
            line: None,
            test: Some("checks::alternate".into()),
        };
        let edited = draft.expand(case.clone(), "alternate".into(), &case.old)?;
        assert_eq!(edited.test, case.test);
        assert_eq!(edited.exact_test.as_deref(), Some("checks::alternate"));
        Ok(())
    }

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
        let drafts = "[first]\nlike='memory-depth-zero'\nold='other'\nnew='one'\nline=2\ntest='first_test'\n[second]\nlike='memory-depth-zero'\nold='other'\nnew='two'\nline=3\n";
        fs::write(&draft, drafts).unwrap();
        assert!(run(&runner, draft_options()).is_ok());
        fs::write(&draft, drafts.replace("line=3", "line=1")).unwrap();
        assert!(run(&runner, draft_options()).is_err());
        assert_eq!(fs::read_to_string(&src).unwrap(), source);
        let both = || Options {
            prefixes: vec!["memory-depth-".into()],
            ..options(None)
        };
        fs::write(&src, format!("{source}self.max_depth > 64")).unwrap();
        assert!(run(&runner, both()).is_ok());
        fs::write(&src, source).unwrap();
        assert_eq!(
            run(&runner, both()).err().map(|e| e.to_string()).as_deref(),
            Some("source expression changed for memory-depth-upper: expected 1, found 0")
        );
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

    #[test]
    fn cache_rejects_aliases_partial_publication_and_nested_outputs() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "preview-lease")?;
        let root = tmp.path();
        let dir = root.join("target/debug/xtask-preview-v1");
        let active = dir.join("active");
        let build = dir.join("build");
        let ready = dir.join("ready");
        let idle = || Cache::acquire(root, root);
        std::os::unix::fs::symlink(root, root.join("target"))?;
        assert!(matches!(idle(), Ok(None)));
        assert!(!root.join("debug").exists());
        fs::remove_file(root.join("target"))?;
        fs::create_dir_all(&dir)?;
        assert!(matches!(Cache::acquire(root, &dir), Ok(None)));
        assert!(!active.exists());
        let lease = idle()?.context("fresh lease")?;
        assert!(!lease.reused());
        assert!(matches!(idle(), Ok(None)));
        assert!(active.is_dir());
        lease.release()?;
        assert!(!active.exists() && !ready.exists());

        for (has_build, has_stamp) in [(false, true), (true, false), (true, true)] {
            if has_build {
                fs::create_dir(&build)?;
            }
            if has_stamp {
                fs::write(&ready, b"invalid stamp")?;
            }
            assert!(matches!(idle(), Ok(None)));
            assert!(!active.exists());
            if has_build {
                fs::remove_dir(&build)?;
            }
            if has_stamp {
                fs::remove_file(&ready)?;
            }
        }
        Ok(())
    }

    #[test]
    fn cargo_artifact_stream_requires_a_matching_fresh_build_and_final_status() -> Result<()> {
        let mut case: Case = serde_json::from_value(
            json!({"name":"probe","file":"src/lib.rs","old":"A","new":"B","test":"probe","target":"--lib","occurrence":1,"package":"weekend-db"}),
        )?;
        let mut row = json!({"reason":"compiler-artifact","target":{"name":"weekend_db","kind":["rlib"]},"executable":"unit","fresh":false,"profile":{"test":true}});
        let end = json!({"reason":"build-finished","success":true});
        let seen = BTreeSet::new();
        for (target, name, kind, expected) in [
            ("--lib", "weekend_db", "rlib", true),
            ("--lib", "weekend_db", "lib", true),
            ("--lib", "weekend_db", "bin", false),
            ("--lib", "other", "lib", false),
            ("--bins", "probe", "bin", true),
            ("--bins", "probe", "test", false),
        ] {
            case.target = target.into();
            row["target"] = json!({"name":name,"kind":[kind]});
            let check = |log: &str| fresh_build(log, &case, Builds::Mutant(&seen));
            assert_eq!(check(&format!("{row}\n{end}")), expected);
            assert!(!check(&format!("{row}\n{row}")));
            for (field, bad) in [
                ("reason", json!("compiler-message")),
                ("executable", Value::Null),
                ("fresh", Value::Null),
            ] {
                let mut invalid = row.clone();
                invalid[field] = bad;
                assert!(!check(&format!("{invalid}\n{end}")));
            }
        }

        case.target = "--test".into();
        case.file = "src/main.rs".into();
        row["target"] = json!({"name":"probe","kind":["test"]});
        let bin = json!({"reason":"compiler-artifact","target":{"name":"weekend-db","kind":["bin"],"src_path":"/child/src/main.rs"},"profile":{"test":false},"executable":"app","fresh":false});
        for (name, test, valid) in [
            ("weekend-db", false, true),
            ("other", false, false),
            ("weekend-db", true, false),
        ] {
            let mut child = bin.clone();
            child["target"]["name"] = json!(name);
            child["profile"]["test"] = json!(test);
            assert_eq!(
                fresh_build(
                    &format!("{row}\n{child}\n{end}"),
                    &case,
                    Builds::Mutant(&seen)
                ),
                valid
            );
        }
        Ok(())
    }
}

// Inject exactly one filesystem result at the cache boundary. No mount,
// permissions or global state changes are needed to model a different device.
#[cfg(test)]
mod cache {
    use super::*;
    use std::io;
    use std::os::unix::fs::MetadataExt;

    thread_local! {
        static FAULT: std::cell::Cell<&'static str> = const { std::cell::Cell::new("") };
    }
    fn denied(path: &Path) -> bool {
        let name = FAULT.get();
        !name.is_empty() && path.file_name() == Some(std::ffi::OsStr::new(name))
    }
    pub(super) fn make(p: &Path) -> io::Result<()> {
        if denied(p) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        fs::create_dir(p)
    }
    pub(super) struct Device(u64);
    impl Device {
        pub(super) fn dev(&self) -> u64 {
            self.0
        }
    }
    pub(super) fn meta(p: &Path) -> io::Result<Device> {
        Ok(Device(
            fs::metadata(p)?.dev() ^ u64::from(FAULT.get() == "device"),
        ))
    }
    pub(super) fn stat(p: impl AsRef<Path>) -> io::Result<fs::Metadata> {
        let path = p.as_ref();
        if denied(path) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        fs::symlink_metadata(path)
    }
    pub(super) fn acquire(root: &Path, fault: &'static str) -> Result<Option<Cache>> {
        struct Restore(&'static str);
        impl Drop for Restore {
            fn drop(&mut self) {
                FAULT.set(self.0);
            }
        }
        let _guard = Restore(FAULT.replace(fault));
        Cache::acquire(root, root)
    }
}
