#[cfg(test)]
mod tests_local {
    use super::*;
    use crate::catalog;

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
            manifest_scope(&root).unwrap_err().to_string(),
            "git metadata cannot establish manifest scope"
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
