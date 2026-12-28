#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::catalog;
    // Simulate a metadata response and a file change *between* Cargo input
    // snapshots. All other calls, including the catalog suite, use real Cargo.
    use std::cell::Cell;
    use std::process::{ExitStatus, Output};

    thread_local! {
        static LOCK_PATHS: std::cell::RefCell<Option<Vec<PathBuf>>> = const { std::cell::RefCell::new(None) };
    }
    pub(super) fn probe(path: &Path) -> std::io::Result<fs::Metadata> {
        LOCK_PATHS.with_borrow_mut(|paths| {
            let Some(paths) = paths else {
                return fs::symlink_metadata(path);
            };
            paths.push(path.to_owned());
            Err(std::io::ErrorKind::NotFound.into())
        })
    }

    #[cfg(unix)]
    #[test]
    fn lock_search_stops_at_the_checkout_or_the_last_parent() {
        // Discovery validates manifest names first. Exercise the helper's
        // defensive stop separately, with all metadata lookups scripted.
        for (manifest, expected) in [
            (
                "nested/Cargo.toml",
                ["/repo/nested/Cargo.lock", "/repo/Cargo.lock"],
            ),
            (
                "/detached/Cargo.toml",
                ["/detached/Cargo.lock", "/Cargo.lock"],
            ),
        ] {
            LOCK_PATHS.replace(Some(Vec::new()));
            let pins = lock_pins(Path::new("/repo"), &BTreeSet::from([manifest.to_owned()]));
            let paths = LOCK_PATHS.take();
            assert_eq!(pins.ok(), Some(BTreeMap::new()));
            assert_eq!(paths.unwrap(), expected.map(PathBuf::from));
        }
    }

    struct Response {
        root: PathBuf,
        metadata: Value,
        rewrite: Option<&'static str>,
    }
    thread_local! { static RESPONSE: Cell<Option<Response>> = const { Cell::new(None) }; }
    pub(super) struct Metadata(Command);
    pub(super) fn cargo() -> Metadata {
        Metadata(Command::new("cargo"))
    }
    impl Metadata {
        pub(super) fn args(&mut self, args: [&str; 7]) -> &mut Self {
            self.0.args(args);
            self
        }
        pub(super) fn arg(&mut self, arg: PathBuf) -> &mut Self {
            self.0.arg(arg);
            self
        }
        pub(super) fn current_dir(&mut self, dir: &Path) -> &mut Self {
            self.0.current_dir(dir);
            self
        }
        pub(super) fn output(&mut self) -> std::io::Result<Output> {
            let Some(reply) = RESPONSE.take() else {
                return self.0.output();
            };
            assert_eq!(self.0.get_current_dir(), Some(reply.root.as_path()));
            let args = self.0.get_args().collect::<Vec<_>>();
            assert_eq!(
                args[..7],
                [
                    "metadata",
                    "--offline",
                    "--locked",
                    "--no-deps",
                    "--format-version",
                    "1",
                    "--manifest-path"
                ]
            );
            assert_eq!(args[7], reply.root.join("Cargo.toml"));
            if let Some(path) = reply.rewrite {
                fs::write(reply.root.join(path), "changed during discovery")?;
            }
            Ok(Output {
                status: ExitStatus::default(),
                stdout: serde_json::to_vec(&reply.metadata)?,
                stderr: Vec::new(),
            })
        }
    }

    fn replay(
        root: &Path,
        rewrite: Option<&'static str>,
        edit: impl FnOnce(&mut Value),
    ) -> Result<Discovery> {
        let package = |name: &str, kind: &str, src: &str| {
            json!({
                "id":name,"name":name,"manifest_path":root.join("Cargo.toml"),
                "targets":[{"name":name,"kind":[kind],"src_path":root.join(src)}]
            })
        };
        let mut metadata = json!({
            "workspace_root":root,
            "workspace_members":["witness"],
            "packages":[package("dependency","lib","src/lib.rs"),package("witness","lib","src/lib.rs")]
        });
        edit(&mut metadata);
        RESPONSE.set(Some(Response {
            root: root.into(),
            metadata,
            rewrite,
        }));
        let result = discover(root, false);
        assert!(RESPONSE.take().is_none());
        result
    }
    #[test]
    fn metadata_scope_detects_manifest_lock_catalog_and_membership_drift() {
        let (_guard, root) = catalog::sample("metadata-drift");
        for file in ["Cargo.toml", "Cargo.lock", CATALOG, "probe/Cargo.toml"] {
            let original = fs::read(root.join(file)).ok();
            let failure = replay(&root, Some(file), |_| {})
                .err()
                .map(|e| e.to_string());
            let msg = if file == "probe/Cargo.toml" {
                "Cargo manifest scope changed during metadata discovery"
            } else {
                "Cargo inputs changed during metadata discovery"
            };
            assert_eq!(failure.as_deref(), Some(msg), "{file}");
            match original {
                Some(bytes) => fs::write(root.join(file), bytes).unwrap(),
                None => fs::remove_file(root.join(file)).unwrap(),
            };
        }
        fs::remove_file(root.join("Cargo.lock")).unwrap();
        let failure = replay(&root, Some("Cargo.lock"), |_| {})
            .err()
            .map(|e| e.to_string());
        assert_eq!(
            failure.as_deref(),
            Some("workspace lock was absent before metadata: Cargo.lock")
        );
    }
    #[test]
    fn metadata_rejects_unsupported_kinds_and_colliding_qualified_identities() {
        let (_guard, root) = catalog::sample("metadata-kind");
        for kinds in [json!([]), json!(["lib", "experimental"])] {
            let failure = replay(&root, None, |m| {
                m["packages"][1]["targets"][0]["kind"] = kinds
            })
            .err()
            .map(|e| e.to_string());
            assert_eq!(failure.as_deref(), Some("unknown Cargo target kind"));
        }
        let failure = replay(&root, None, |m| {
            let list = m["packages"][1]["targets"].as_array_mut().unwrap();
            list.push(list[0].clone());
        })
        .err()
        .map(|e| e.to_string());
        assert_eq!(failure.as_deref(), Some("duplicate Cargo target identity"));
    }
    #[test]
    fn metadata_keeps_sorted_targets_from_every_member_and_omits_nonmembers() {
        let (_guard, root) = catalog::sample("metadata-members");
        fs::create_dir(root.join("sibling")).unwrap();
        fs::write(root.join("sibling/Cargo.toml"), "").unwrap();
        fs::write(
            root.join(CATALOG),
            json!({"schema_version":1,"manifests":["Cargo.toml","sibling/Cargo.toml"]}).to_string(),
        )
        .unwrap();
        let result =
            replay(&root, None, |m| {
                let mut second = m["packages"][1].clone();
                second["name"] = json!("other");
                second["id"] = json!("other");
                second["manifest_path"] = json!(root.join("sibling/Cargo.toml"));
                m["packages"][1]["targets"].as_array_mut().unwrap().push(
                    json!({"name":"z","kind":["test"],"src_path":root.join("tests/smoke.rs")}),
                );
                m["packages"][1]["targets"].as_array_mut().unwrap().push(
                    json!({"name":"a","kind":["test"],"src_path":root.join("tests/smoke.rs")}),
                );
                m["packages"].as_array_mut().unwrap().push(second);
                m["workspace_members"] = json!(["witness", "other"]);
            });
        assert!(result.is_ok());
        let d = result.unwrap();
        assert_eq!(
            d.targets
                .iter()
                .map(|v| v["target"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["other::witness", "witness::witness"]
        );
        assert_eq!(
            d.scope["workspaces"][0]["members"],
            json!(["Cargo.toml", "sibling/Cargo.toml"])
        );
        assert_eq!(d.scope["excluded_targets"][0]["name"], "a");
        assert_eq!(d.scope["excluded_targets"][1]["name"], "z");
    }
    #[test]
    fn archive_members_need_both_root_and_nested_manifests() {
        let (_guard, root) = catalog::sample("bare-archive");
        let archive = root.join("archive");
        fs::create_dir_all(archive.join("member")).unwrap();
        fs::write(archive.join("Cargo.toml"), "").unwrap();
        fs::write(archive.join("member/Cargo.toml"), "").unwrap();
        assert_eq!(
            manifest_scope(&archive).ok(),
            Some((
                BTreeSet::from(["Cargo.toml".into(), "member/Cargo.toml".into()]),
                "filesystem"
            ))
        );
    }

    #[cfg(unix)]
    #[test]
    fn archive_directory_alias_is_rejected_even_as_the_only_entry() {
        let (_guard, root) = catalog::sample("only-alias");
        let archive = root.join("only");
        fs::create_dir(&archive).unwrap();
        std::os::unix::fs::symlink(root.join("src"), archive.join("alias")).unwrap();
        let result = manifest_scope(&archive);
        assert_eq!(
            result.err().map(|e| e.to_string()).as_deref(),
            Some("symlink directory cannot establish filesystem manifest scope")
        );
    }

    #[test]
    fn git_scope_must_belong_to_the_expected_worktree() {
        let (_guard, root) = catalog::sample("mismatched-worktree");
        assert!(git(&root, &["init", "--quiet"]).unwrap().status.success());
        assert!(
            git(&root, &["config", "--local", "core.worktree", "../src"])
                .unwrap()
                .status
                .success()
        );
        let top = git(&root, &["rev-parse", "--show-toplevel"]).unwrap();
        assert!(top.status.success());
        assert_eq!(
            Path::new(String::from_utf8(top.stdout).unwrap().trim_end()),
            root.join("src")
        );
        assert_eq!(
            manifest_scope(&root)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("git source root mismatch")
        );
    }

    #[test]
    fn subdirectory_walker_uses_its_own_scope_and_unreadable_index_is_fatal() {
        let (_guard, root) = catalog::sample("git-scope");
        assert!(git(&root, &["init", "--quiet"]).unwrap().status.success());
        let nested = root.join("nested");
        fs::create_dir(&nested).unwrap();
        fs::write(nested.join("Cargo.toml"), "").unwrap();
        assert_eq!(
            manifest_scope(&nested).ok(),
            Some((BTreeSet::from([String::from("Cargo.toml")]), "filesystem"))
        );
        fs::write(root.join(".git/index"), "incomplete index").unwrap();
        assert_eq!(
            manifest_scope(&root)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("git cannot enumerate Cargo manifest scope")
        );
    }
    #[test]
    fn malformed_catalog_parent_cannot_select_root_only_discovery() {
        let (_guard, root) = catalog::sample("catalog-parent");
        fs::remove_dir_all(root.join("docs/decisions")).unwrap();
        fs::write(root.join("docs/decisions"), "not a directory").unwrap();
        let rejected = discover(&root, false).err();
        assert!(rejected.as_ref().is_some_and(|e| e.is::<std::io::Error>()));
    }

    #[test]
    fn archive_walk_excludes_only_generated_trees_and_detects_aliased_files() {
        let (_guard, root) = catalog::sample("walk-files");
        fs::create_dir_all(root.join("nested/.git")).unwrap();
        fs::write(root.join("nested/.git/Cargo.toml"), "").unwrap();
        fs::create_dir_all(root.join("build")).unwrap();
        fs::write(root.join("build/Cargo.toml"), "").unwrap();
        fs::write(root.join("probe/Cargo.toml"), "").unwrap();
        assert_eq!(
            manifest_scope(&root).ok(),
            Some((
                BTreeSet::from([
                    "Cargo.toml".to_string(),
                    "build/Cargo.toml".to_string(),
                    "probe/Cargo.toml".to_string()
                ]),
                "filesystem"
            ))
        );
        assert_eq!(
            checked_file(&root, "Cargo.toml").ok(),
            Some(root.join("Cargo.toml"))
        );
        assert!(checked_file(&root, "src").is_err());
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("Cargo.toml", root.join("alias")).unwrap();
            assert!(checked_file(&root, "alias").is_err());
            std::os::unix::fs::symlink("build", root.join("copy")).unwrap();
            assert_eq!(
                manifest_scope(&root).unwrap_err().to_string(),
                "symlink directory cannot establish filesystem manifest scope"
            );
        }
    }

    #[test]
    fn malformed_catalog_or_unusable_repository_metadata_cannot_fall_back() {
        let (_guard, root) = catalog::sample("bad-schema");
        for (input, msg) in [
            (
                json!({"schema_version":2,"manifests":[]}),
                "unknown workspace catalog schema",
            ),
            (
                json!({"schema_version":1,"manifests":[],"extra":true}),
                "unknown workspace catalog schema",
            ),
            (
                json!({"schema_version":1,"manifests":false}),
                "catalog manifests required",
            ),
            (
                json!({"schema_version":1,"manifests":[42]}),
                "catalog manifest name required",
            ),
        ] {
            fs::write(root.join(CATALOG), input.to_string()).unwrap();
            assert_eq!(
                discover(&root, false)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some(msg)
            );
        }
        fs::write(root.join(".git"), "invalid metadata").unwrap();
        assert_eq!(
            manifest_scope(&root)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("git metadata cannot establish manifest scope")
        );
        fs::remove_file(root.join(".git")).unwrap();
        fs::write(root.join("Cargo.toml"), "[broken").unwrap();
        fs::remove_file(root.join(CATALOG)).unwrap();
        assert!(
            discover(&root, false)
                .is_err_and(|e| e.to_string().starts_with("Cargo metadata for Cargo.toml:"))
        );
    }

    #[test]
    fn duplicate_target_names_require_workspace_and_kind_and_stable_sorting() {
        let (_guard, root) = catalog::sample("duplicate-ids");
        fs::create_dir_all(root.join("alt/src")).unwrap();
        fs::create_dir_all(root.join("alt/tests")).unwrap();
        fs::copy(root.join("Cargo.toml"), root.join("alt/Cargo.toml")).unwrap();
        fs::copy(root.join("Cargo.lock"), root.join("alt/Cargo.lock")).unwrap();
        fs::write(root.join("alt/src/lib.rs"), "").unwrap();
        fs::write(root.join("alt/tests/smoke.rs"), "").unwrap();
        fs::write(
            root.join(CATALOG),
            json!({"schema_version":1,"manifests":["alt/Cargo.toml","Cargo.toml"]}).to_string(),
        )
        .unwrap();
        let d = discover(&root, false);
        assert!(d.is_ok());
        let d = d.unwrap();
        assert_eq!(d.scope["workspaces"].as_array().unwrap().len(), 2);
        assert_eq!(d.scope["lockfiles_sha256"].as_object().unwrap().len(), 2);
        assert_eq!(d.scope["manifests_sha256"].as_object().unwrap().len(), 2);
        assert_eq!(d.targets.len(), 2);
        assert_eq!(d.targets[0]["target"], "Cargo.toml::witness::lib::witness");
        assert_eq!(
            d.targets[1]["target"],
            "alt/Cargo.toml::witness::lib::witness"
        );
        assert_eq!(
            d.scope["excluded_targets"][0]["target"],
            "Cargo.toml::witness::test::smoke"
        );
        assert_eq!(
            d.scope["excluded_targets"][1]["target"],
            "alt/Cargo.toml::witness::test::smoke"
        );
    }

    #[test]
    fn git_catalog_cannot_silently_admit_an_untracked_workspace_member() {
        let (_guard, root) = catalog::sample("workspace");
        fs::create_dir_all(root.join("member/src")).unwrap();
        fs::write(root.join("member/src/lib.rs"), "").unwrap();
        fs::write(
            root.join("member/Cargo.toml"),
            "[package]\nname='member'\nversion='0.0.0'\nedition='2024'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers=['member']\nresolver='3'\n",
        )
        .unwrap();
        fs::write(
            root.join("Cargo.lock"),
            "version = 4\n\n[[package]]\nname = \"member\"\nversion = \"0.0.0\"\n",
        )
        .unwrap();
        assert!(git(&root, &["init", "--quiet"]).unwrap().status.success());
        assert!(git(&root, &["add", "Cargo.toml"]).unwrap().status.success());
        assert_eq!(
            discover(&root, false)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("Cargo workspace member outside catalog manifest scope")
        );
        fs::remove_file(root.join(CATALOG)).unwrap();
        let d = discover(&root, false);
        assert!(d.is_ok());
        let d = d.unwrap();
        assert_eq!(d.scope["manifest_basis"], "root-workspace");
        assert_eq!(d.scope["manifests_sha256"].as_object().unwrap().len(), 2);
        assert_eq!(d.targets[0]["target"], "member::member");
        assert!(
            git(&root, &["add", "member/Cargo.toml"])
                .unwrap()
                .status
                .success()
        );
        fs::write(
            root.join(CATALOG),
            json!({"schema_version":1,"manifests":["member/Cargo.toml","Cargo.toml"]}).to_string(),
        )
        .unwrap();
        let full = discover(&root, false).unwrap();
        assert_eq!(full.scope["workspaces"], d.scope["workspaces"]);
        assert_eq!(full.scope["manifests_sha256"], d.scope["manifests_sha256"]);
        assert_eq!(full.scope["lockfiles_sha256"], d.scope["lockfiles_sha256"]);
    }
}
