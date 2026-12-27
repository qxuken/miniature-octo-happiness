#[cfg(test)]
mod tests_artifacts {
    use super::*;
    use crate::support::Scratch;

    #[cfg(unix)]
    #[test]
    fn aliases_preserve_file_notices_without_following_directory_links() -> Result<()> {
        use std::os::unix::fs::symlink;
        let tmp = Scratch::new(&std::env::temp_dir(), "notice-links")?;
        let root = tmp.path();
        let dir = root.join("other");
        fs::create_dir(&dir)?;
        fs::write(dir.join("text"), "notice")?;
        symlink("other", root.join("NOTICE"))?;
        symlink("other/text", root.join("LICENSE"))?;
        let meta = json!({"manifest_path":root.join("Cargo.toml")});
        let (found, issues) = candidates(&meta, root, &root.join("out"))?;
        assert_eq!(found, [(root.join("LICENSE"), root.to_owned())]);
        assert!(issues.is_empty());
        let expected = dir.join("missing/file");
        assert_eq!(
            resolve(&root.join("NOTICE/missing/file")).ok(),
            Some(expected)
        );
        Ok(())
    }

    #[test]
    fn attribution_binds_locked_origin_workspace_and_package_notices() -> Result<()> {
        let temp = Scratch::new(&std::env::temp_dir(), "attribution-inputs")?;
        let root = temp.path();
        let work = root.join("workspace");
        let local = work.join("lib");
        let third = root.join("registry/pkg");
        let sys = root.join("sysroot");
        let copyright = sys.join("share/doc/rust/COPYRIGHT-library.html");
        for dir in [
            &local,
            &third,
            copyright.parent().unwrap(),
            &work.join("LICENSES"),
            &local.join("target"),
            &local.join(".git"),
        ] {
            fs::create_dir_all(dir)?;
        }
        for file in [
            &copyright,
            &work.join("LICENSES/one.txt"),
            &local.join("target/LICENSE"),
            &local.join(".git/COPYING"),
            &local.join("NOTICE.txt"),
            &third.join("legal.md"),
        ] {
            fs::write(file, "text")?;
        }
        for dir in [&local, &third] {
            fs::write(dir.join("Cargo.toml"), "manifest")?;
        }
        let metadata = json!({"workspace_root":work,"packages":[
            {"id":"a","name":"lib","version":"1","license":"MIT","manifest_path":local.join("Cargo.toml")},
            {"id":"b","name":"dependency","version":"2","source":"registry+fixture","license_file":"legal.md","manifest_path":third.join("Cargo.toml")}
        ]});
        let dependency = "[[package]]\nname='dependency'\nversion='2'\nsource='registry+fixture'\n";
        let base = format!("[[package]]\nname='lib'\nversion='1'\n{dependency}");
        let lock = root.join("Cargo.lock");
        let ids = BTreeSet::from(["a".to_string(), "b".to_string()]);
        let collect_at = |label: &str, lock_text: &str| -> Result<Value> {
            fs::write(&lock, lock_text)?;
            collect(
                &metadata,
                &ids,
                &lock,
                &root.join(label),
                &sys,
                &json!({"version":"fixture"}),
            )
        };
        let checksum = "a".repeat(64);
        let complete = format!("{base}checksum='{checksum}'\n");
        let good = collect_at("good", &complete)?;
        assert_eq!(good["attribution_inputs_complete"], true);
        assert_eq!(good["review_items"], json!([]));
        assert_eq!(good["packages"][1]["checksum"], checksum);
        for (i, source) in metadata["packages"].as_array().unwrap().iter().enumerate() {
            for field in ["id", "name", "version", "license", "license_file", "source"] {
                assert_eq!(good["packages"][i][field], source[field]);
            }
        }
        let mut actual = BTreeSet::new();
        for package in good["packages"].as_array().unwrap() {
            for entry in package["notice_files"].as_array().unwrap() {
                actual.insert((
                    entry["source_scope"].as_str().unwrap(),
                    entry["source_relative_path"].as_str().unwrap(),
                ));
                assert_eq!(entry["bytes"], 4);
                assert_eq!(
                    entry["sha256"],
                    sha(&root.join("good").join(entry["file"].as_str().unwrap()))?
                );
            }
        }
        assert_eq!(
            actual,
            BTreeSet::from([
                ("workspace", "LICENSES/one.txt"),
                ("package", "NOTICE.txt"),
                ("package", "legal.md")
            ])
        );
        assert_eq!(
            good["standard_library"]["notice_files"][0]["sha256"],
            sha(&copyright)?
        );
        let duplicate = format!("{complete}{dependency}");
        assert!(
            collect_at("duplicate", &duplicate)
                .unwrap_err()
                .to_string()
                .contains("does not map uniquely")
        );
        assert!(
            collect_at(
                "missing",
                &complete.replace("registry+fixture", "registry+other")
            )
            .is_err()
        );
        for (i, bad) in ["a".repeat(63), "g".repeat(64)].iter().enumerate() {
            let row = collect_at(&format!("bad{i}"), &format!("{base}checksum='{bad}'\n"))?;
            assert_eq!(row["attribution_inputs_complete"], false);
            assert_eq!(row["review_items"].as_array().unwrap().len(), 1);
            assert_eq!(row["review_items"][0]["package"], "b");
        }
        fs::write(&copyright, "")?;
        fs::write(third.join("legal.md"), "")?;
        let incomplete = collect_at("empty", &complete)?;
        assert_eq!(incomplete["attribution_inputs_complete"], false);
        let reasons = incomplete["review_items"].as_array().unwrap();
        assert_eq!(reasons.len(), 3);
        assert!(reasons.iter().any(|r| r["package"] == "rust-stdlib"));
        Ok(())
    }

    #[test]
    fn total_budget_rejects_overflow_before_writing() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "total-notice")?;
        let root = tmp.path();
        let source = root.join("notice");
        fs::write(&source, "123")?;
        let mut copies = Copies {
            destination: root,
            total: MAX_TOTAL - 3,
        };
        assert_eq!(copies.copy(&source, Path::new("last"))?["bytes"], 3);
        assert_eq!(copies.total, MAX_TOTAL);
        for total in [MAX_TOTAL, u64::MAX] {
            copies.total = total;
            assert!(copies.copy(&source, Path::new("excess")).is_err());
            assert!(!root.join("excess").exists());
            assert_eq!(copies.total, total);
        }
        Ok(())
    }
    #[test]
    fn workspace_and_package_notice_discovery_have_distinct_boundaries() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "notice-layout")?;
        let workspace = tmp.path();
        let package = workspace.join("packages/inner");
        let destination = package.join("output");
        for file in [
            "LICENSE",
            "other/NOTICE",
            "packages/inner/COPYING",
            "packages/inner/NOTICE/details",
            "packages/inner/target/NOTICE",
            "packages/inner/.git/COPYING",
            "packages/inner/output/LICENSE",
        ] {
            let path = workspace.join(file);
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, file)?;
        }
        fs::write(package.join("NOTICE/empty"), "")?;
        let manifest = package.join("Cargo.toml");
        let meta = json!({"manifest_path":manifest,"license_file":"NOTICE/empty"});
        let (paths, issues) = candidates(&meta, workspace, &destination)?;
        assert_eq!(
            paths,
            [
                (workspace.join("LICENSE"), workspace.to_owned()),
                (package.join("COPYING"), package.clone()),
                (package.join("NOTICE/details"), package.clone()),
            ]
        );
        assert_eq!(
            issues,
            [format!(
                "notice file is empty: {}",
                Path::new("NOTICE").join("empty").display()
            )]
        );
        let foreign = json!({"manifest_path":manifest,"source":"registry+fixture"});
        let (registry, issues) = candidates(&foreign, workspace, &destination)?;
        assert_eq!(registry, paths[1..]);
        assert!(issues.is_empty());
        assert_eq!(relative(workspace, &package), Path::new("../.."));
        assert_eq!(relative(&package, &package), Path::new(""));
        assert!(!nonempty_file(&package));
        Ok(())
    }

    #[test]
    fn a_declared_missing_notice_requires_review_even_with_another_valid_license() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "missing-notice")?;
        let root = tmp.path();
        fs::write(root.join("LICENSE"), "text")?;
        let meta =
            json!({"manifest_path":root.join("Cargo.toml"), "license_file":"legal/missing.txt"});
        let (found, problems) = candidates(&meta, root, &root.join("out"))?;
        assert_eq!(found, [(root.join("LICENSE"), root.to_owned())]);
        assert_eq!(
            problems,
            ["declared notice is missing or not a file: legal/missing.txt"]
        );
        Ok(())
    }
}
