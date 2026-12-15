use super::discovery::discover;
use std::{fs, path::PathBuf, process::Command};

struct Source(PathBuf);
impl Drop for Source {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}
const MANIFEST: &str = "[package]\nname='witness'\nversion='0.0.0'\nedition='2024'\n[workspace]\n";
const LOCK: &str = "version = 4\n\n[[package]]\nname = \"witness\"\nversion = \"0.0.0\"\n";

impl Source {
    fn new(label: &str) -> Self {
        let root = std::env::temp_dir()
            .canonicalize()
            .unwrap()
            .join(format!("wdb-catalog-{}-{label}", std::process::id()));
        fs::create_dir(&root).unwrap();
        let source = Self(root);
        for dir in [
            "src",
            "tests",
            "docs/decisions",
            "target/nested",
            "probe/build",
        ] {
            fs::create_dir_all(source.0.join(dir)).unwrap();
        }
        for (name, text) in [
            ("Cargo.toml", MANIFEST),
            ("Cargo.lock", LOCK),
            ("src/lib.rs", ""),
            ("tests/smoke.rs", ""),
            ("target/nested/Cargo.toml", ""),
            ("probe/build/Cargo.toml", ""),
        ] {
            fs::write(source.0.join(name), text).unwrap();
        }
        source
    }
    fn catalog(&self, names: &[&str]) {
        let doc = serde_json::json!({"schema_version":1,"manifests":names});
        fs::write(
            self.0.join("docs/decisions/workspaces.json"),
            doc.to_string(),
        )
        .unwrap();
    }
    fn rejected(&self, expected: &str) {
        let err = discover(&self.0, false)
            .err()
            .expect("accepted bad catalog");
        assert!(err.to_string().contains(expected), "{err}");
    }
}

#[test]
fn pins_exact_workspace_and_separates_test_targets() {
    use sha2::{Digest, Sha256};
    let src = Source::new("pins");
    src.catalog(&["Cargo.toml"]);
    let d = discover(&src.0, false).unwrap();
    assert_eq!(d.targets.len(), 1);
    assert_eq!(d.targets[0]["target"], "witness::witness");
    assert_eq!(d.targets[0]["entry"], "src/lib.rs");
    assert_eq!(d.scope["manifest_basis"], "filesystem");
    assert_eq!(d.scope["excluded_targets"][0]["entry"], "tests/smoke.rs");
    assert_eq!(
        d.scope["manifests_sha256"]["Cargo.toml"],
        format!("{:x}", Sha256::digest(MANIFEST))
    );
    assert_eq!(
        d.scope["lockfiles_sha256"]["Cargo.lock"],
        format!("{:x}", Sha256::digest(LOCK))
    );
    let all = discover(&src.0, true).unwrap();
    assert_eq!(all.targets.len(), 2);
    assert_eq!(all.targets[0]["entry"], "tests/smoke.rs");
    assert_eq!(all.scope["excluded_targets"], serde_json::json!([]));
    fs::remove_file(src.0.join("docs/decisions/workspaces.json")).unwrap();
    assert_eq!(
        discover(&src.0, false).unwrap().scope["mode"],
        "root_workspace"
    );
}

#[test]
fn rejects_duplicate_omitted_and_noncanonical_entries() {
    let src = Source::new("bad");
    src.catalog(&["Cargo.toml", "Cargo.toml"]);
    src.rejected("duplicate catalog manifest");
    for name in [
        "",
        "./Cargo.toml",
        "tests/../Cargo.toml",
        "src//lib.rs",
        "C:Cargo.toml",
        "src\\lib.rs",
    ] {
        src.catalog(&[name]);
        src.rejected("portable repository-relative");
    }
    src.catalog(&["src/lib.rs"]);
    src.rejected("must be a Cargo.toml");
    src.catalog(&[]);
    src.rejected("scope differs");
    src.catalog(&["Cargo.toml"]);
    fs::write(src.0.join("tests/Cargo.toml"), "").unwrap();
    src.rejected("scope differs");
}

#[test]
fn git_index_controls_the_catalog_scope() {
    let src = Source::new("git");
    src.catalog(&["Cargo.toml"]);
    for args in [["init", "--quiet"], ["add", "Cargo.toml"]] {
        assert!(
            Command::new("git")
                .args(args)
                .current_dir(&src.0)
                .env_remove("GIT_DIR")
                .env_remove("GIT_WORK_TREE")
                .env_remove("GIT_INDEX_FILE")
                .env_remove("GIT_COMMON_DIR")
                .status()
                .unwrap()
                .success()
        );
    }
    fs::write(src.0.join("tests/Cargo.toml"), "").unwrap();
    assert_eq!(
        discover(&src.0, false).unwrap().scope["manifest_basis"],
        "git-tracked"
    );
    src.catalog(&["Cargo.toml", "tests/Cargo.toml"]);
    src.rejected("scope differs");
}
