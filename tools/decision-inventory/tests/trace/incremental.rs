//! Selection baseline for development only. No observations, verdicts,
//! binaries or cached successes. A partial pass never advances the baseline.
use super::*;
use std::io::Write;

fn hash(bytes: impl AsRef<[u8]>) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// A nested impl affects the entire crate. Do not assume an item or
// an unfamiliar macro expansion is local just because it is in a test.
#[derive(Default)]
struct Shared(bool);
impl<'a> syn::visit::Visit<'a> for Shared {
    fn visit_item(&mut self, _: &'a syn::Item) {
        self.0 = true;
    }
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        if ![
            "assert",
            "assert_eq",
            "assert_ne",
            "matches",
            "vec",
            "format",
            "panic",
            "unreachable",
        ]
        .iter()
        .any(|name| m.path.is_ident(name))
        {
            self.0 = true;
            return;
        }
        // syn treats macro arguments as opaque tokens. Even assert!(...)
        // can contain a block defining an impl or another macro expansion.
        match m.parse_body_with(
            syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
        ) {
            Ok(args) => {
                for arg in &args {
                    self.visit_expr(arg);
                }
            }
            Err(_) => self.0 = true,
        }
    }
}

// Everything outside an isolated test body (including its name, attributes,
// signature and line layout) remains in the shared dependency digest. A
// moved assertion in another test can invalidate a location-bound replay.
fn fragment(source: &str) -> (String, BTreeMap<String, String>) {
    fn collect(items: &[syn::Item], bodies: &mut Vec<(String, std::ops::Range<usize>)>) {
        use syn::spanned::Spanned;
        for item in items {
            match item {
                syn::Item::Mod(m) => {
                    if let Some((_, items)) = &m.content {
                        collect(items, bodies)
                    }
                }
                syn::Item::Fn(f)
                    if matches!(f.vis, syn::Visibility::Inherited)
                        && f.attrs.len() == 1
                        && f.attrs[0].path().is_ident("test") =>
                {
                    let mut shared = Shared::default();
                    syn::visit::Visit::visit_block(&mut shared, &f.block);
                    if !shared.0 {
                        bodies.push((f.sig.ident.to_string(), f.block.span().byte_range()));
                    }
                }
                _ => {}
            }
        }
    }
    let mut bodies = vec![];
    if let Ok(file) = syn::parse_file(source) {
        collect(&file.items, &mut bodies);
    }
    let mut shared = String::new();
    let mut tests = BTreeMap::new();
    let mut end = 0;
    for (name, range) in bodies {
        // A callable test or an ambiguous name may have other consumers.
        if source.matches(&name).count() != 1 {
            continue;
        }
        shared.push_str(&source[end..range.start]);
        let body = &source[range.clone()];
        shared.push_str(&"\n".repeat(body.matches('\n').count()));
        // Keep the position of any other code on the last line.
        shared.push_str(&" ".repeat(body.rsplit('\n').next().unwrap().len()));
        tests.insert(name, hash(body));
        end = range.end;
    }
    shared.push_str(&source[end..]);
    (hash(shared), tests)
}

// Configured executables and target specs can change without changing the
// path in Cargo's configuration. This is deliberately a conservative scan,
// not a TOML parser. Quoted and dotted keys, inline tables and [env] all
// count, and escaped keys are ambiguous. Aliases and build.jobs stay usable.
fn uncertain_config(text: &str) -> bool {
    if text.contains('\\') {
        return true;
    }
    let compact: String = text
        .chars()
        .filter(|&c| !c.is_ascii_whitespace() && !matches!(c, '"' | '\''))
        .collect();
    [
        "include",
        "[env]",
        "env.",
        "env=",
        "target=",
        "rustc=",
        "rustc-wrapper=",
        "rustc-workspace-wrapper=",
        "rustdoc=",
        "rustflags=",
        "rustdocflags=",
        "linker=",
        "runner=",
        "ar=",
        "paths=",
        // A local patch or replacement source can change in place without
        // changing the path, the lockfile, or any tracked repository input.
        "path=",
        "directory=",
        "local-registry=",
    ]
    .iter()
    .any(|&key| compact.contains(key))
}

fn cargo_configs(root: &Path, home: &Path) -> Option<BTreeMap<PathBuf, String>> {
    let mut configs = BTreeMap::new();
    for dir in root
        .ancestors()
        .map(|p| p.join(".cargo"))
        .chain([home.to_owned()])
    {
        for file in ["config", "config.toml"] {
            let path = dir.join(file);
            match fs::read(&path) {
                Ok(bytes) => {
                    if uncertain_config(std::str::from_utf8(&bytes).ok()?) {
                        return None;
                    }
                    configs.insert(path, hash(bytes));
                }
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => return None,
            }
        }
    }
    Some(configs)
}

fn tool_override(key: &str) -> bool {
    matches!(
        key.strip_prefix("CARGO_BUILD_").unwrap_or(key),
        "RUSTC"
            | "RUSTC_WRAPPER"
            | "RUSTC_WORKSPACE_WRAPPER"
            | "RUSTDOC"
            | "RUSTFLAGS"
            | "RUSTDOCFLAGS"
            | "RUST_TARGET_PATH"
            | "CARGO_ENCODED_RUSTFLAGS"
            | "CARGO_ENCODED_RUSTDOCFLAGS"
    ) || key == "CARGO_BUILD_TARGET"
        || (key.starts_with("CARGO_TARGET_")
            && ["_LINKER", "_RUNNER", "_AR", "_RUSTFLAGS", "_RUSTDOCFLAGS"]
                .iter()
                .any(|&suffix| key.ends_with(suffix)))
        || key == "LD"
        || [
            "CC", "CXX", "AR", "CFLAGS", "CXXFLAGS", "ARFLAGS", "LDFLAGS",
        ]
        .iter()
        .any(|&tool| {
            key == tool
                || key
                    .strip_prefix(tool)
                    .is_some_and(|rest| rest.starts_with('_'))
                || key.strip_prefix("HOST_") == Some(tool)
                || key.strip_prefix("TARGET_") == Some(tool)
        })
}

fn environment(
    vars: impl IntoIterator<Item = (std::ffi::OsString, std::ffi::OsString)>,
) -> (BTreeMap<String, String>, bool) {
    let mut values = BTreeMap::new();
    let mut uncertain = false;
    for (key, value) in vars {
        // The switch controls only the optional telemetry sidecar.
        if key == "WDB_PREVIEW_TIMINGS" {
            continue;
        }
        let name = key.to_string_lossy().to_ascii_uppercase();
        uncertain |= !value.is_empty() && tool_override(&name);
        if [
            "CARGO", "RUST", "WDB_", "WEEKEND_", "MACOSX", "SDKROOT", "CC", "CXX", "AR", "LD",
            "DYLD", "PATH", "TARGET", "HOST",
        ]
        .iter()
        .any(|&prefix| name.starts_with(prefix))
        {
            values.insert(hash(key.as_encoded_bytes()), hash(value.as_encoded_bytes()));
        }
    }
    (values, uncertain)
}

fn dependencies(root: &Path, target: &str) -> Value {
    let version = |cmd: &str| {
        let out = Command::new(cmd)
            .arg("-vV")
            .current_dir(root)
            .output()
            .unwrap();
        assert!(out.status.success());
        String::from_utf8(out.stdout).unwrap()
    };
    let (vars, uncertain) = environment(std::env::vars_os());
    // Do not retain environment values or external configuration text.
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".cargo")));
    let configs = home.and_then(|home| {
        if uncertain {
            return None;
        }
        // Both build commands start below ignored target directories.
        let r1 = root.join("target/r1");
        let mut all = cargo_configs(&r1.join("observed-preview").join(profile()), &home)?;
        all.extend(cargo_configs(
            &r1.join(format!("{}-preview", scope().directory()))
                .join(profile()),
            &home,
        )?);
        Some(all)
    });
    json!({
        "version":1, "root":root, "host":host(), "profile":profile(),
        "target":target,"partition":scope().directory(), "env":vars,
        "cargo":version("cargo"),"rustc":version("rustc"),
        "runner":runner_hash(), "configs":configs,
    })
}

fn local_module(file: &str, modules: &BTreeSet<&str>) -> bool {
    let Some(key) = file.strip_prefix(BASE).and_then(|s| s.strip_prefix('/')) else {
        return false;
    };
    file.ends_with(".rs") && modules.contains(super::super::super::fixture_module(key).0.as_str())
}

// Cargo resolves path patches as local packages, even when a manifest and
// lockfile never change. Only narrow when their inputs are in the checkout.
fn local_graph(root: &Path, manifest: &str, tracked: &BTreeSet<&str>) -> Option<()> {
    let result = Command::new("cargo")
        .current_dir(root)
        .args([
            "metadata",
            "--locked",
            "--offline",
            "--all-features",
            "--format-version",
            "1",
            "--manifest-path",
            manifest,
        ])
        .output()
        .ok()?;
    result.status.success().then_some(())?;
    let graph: Value = serde_json::from_slice(&result.stdout).ok()?;
    let check = |path: &Value| {
        let path = Path::new(path.as_str()?).canonicalize().ok()?;
        let relative = path.strip_prefix(root).ok()?.to_str()?.replace('\\', "/");
        tracked.contains(relative.as_str()).then_some(())
    };
    let mut local = false;
    for package in graph["packages"].as_array()? {
        // A system library can change independently of Cargo's inputs,
        // including via pkg-config or SQLITE3_LIB_DIR. Only the pinned
        // ring build compiles its native library from locked sources.
        match package.get("links")? {
            Value::Null => {}
            Value::String(link)
                if link == "ring_core_0_17_14_"
                    && package["name"] == "ring"
                    && package["version"] == "0.17.14"
                    && package["source"].is_string() => {}
            _ => return None,
        }
        if package.get("source")?.is_null() {
            local = true;
            check(&package["manifest_path"])?;
            for target in package["targets"].as_array()? {
                check(&target["src_path"])?;
            }
        }
    }
    local.then_some(())
}

pub(super) struct Baseline {
    path: PathBuf,
    state: Value,
}

impl Baseline {
    pub(super) fn capture(
        root: &Path,
        target: &str,
        inventory: &Value,
        hashes: [String; 2],
    ) -> Self {
        let target_spec = TARGETS
            .iter()
            .find(|e| e.0 == target)
            .expect("known preview target");
        let mut deps = dependencies(root, target);
        deps["target_spec"] = json!(target_spec);
        deps["inputs"] = json!(hashes);
        let modules = inventory["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|d| d["target"] == target && scope().includes(d))
            .map(|d| d["location"]["file"].as_str().unwrap())
            .collect();
        let mut tests = BTreeMap::new();
        let inputs = git(root, &["ls-files", "-z"]);
        let tracked = inputs.split_terminator('\0').collect::<BTreeSet<_>>();
        let manifests = BTreeSet::from([
            "Cargo.toml",
            "tools/decision-inventory/Cargo.toml",
            target_spec.1,
        ]);
        let uncertain = deps["configs"].is_null()
            || manifests
                .iter()
                .any(|manifest| local_graph(root, manifest, &tracked).is_none());
        for file in inputs.split_terminator('\0') {
            let path = root.join(file);
            let meta = path.symlink_metadata().unwrap();
            assert!(meta.is_file(), "unexpected input {file}");
            #[cfg(unix)]
            let mode = std::os::unix::fs::PermissionsExt::mode(&meta.permissions());
            #[cfg(not(unix))]
            let mode = meta.permissions().readonly();
            let bytes = fs::read(path).unwrap();
            let shared = if local_module(file, &modules) {
                let (shared, bodies) = fragment(std::str::from_utf8(&bytes).unwrap());
                tests.insert(file, bodies);
                shared
            } else {
                hash(bytes)
            };
            deps[file] = json!([mode, shared]);
        }
        let path = root
            .join("target/r1")
            .join(format!("{}-preview", scope().directory()))
            .join(profile())
            .join("incremental")
            .join(format!("{}.json", target.replace("::", "--")));
        Self {
            path,
            state: json!({"dependencies":digest(&deps),"tests":tests,"uncertain":uncertain}),
        }
    }

    pub(super) fn selection(&self) -> Option<Names> {
        if self.state["uncertain"] == true {
            return None;
        }
        let bytes = fs::read(&self.path).ok()?;
        let cache: Value = serde_json::from_slice(&bytes).ok()?;
        let old = &cache["state"];
        if old["uncertain"] != false
            || cache["digest"] != digest(old)
            || old["dependencies"] != self.state["dependencies"]
        {
            return None;
        }
        let files = |state: &Value| {
            serde_json::from_value::<BTreeMap<String, BTreeMap<String, String>>>(
                state["tests"].clone(),
            )
            .ok()
        };
        let old = files(old)?;
        let new = files(&self.state)?;
        if old.keys().ne(new.keys()) {
            return None;
        }
        let mut names = Names::new();
        for (file, tests) in &new {
            let prior = old.get(file)?;
            if tests.keys().ne(prior.keys()) {
                return None;
            }
            for (name, body) in tests {
                if prior.get(name) != Some(body) {
                    names.insert(name.clone());
                }
            }
        }
        (!names.is_empty()).then_some(names)
    }

    pub(super) fn finish(self, root: &Path, target: &str, inventory: &Value, full: bool) {
        require_tracked_fixtures(root);
        let hashes = ["inventory.json", "review.json"]
            .map(|name| hash(fs::read(root.join("target/r1/review").join(name)).unwrap()));
        assert!(
            Self::capture(root, target, inventory, hashes).state == self.state,
            "inputs changed during preview, rerun"
        );
        if full {
            self.save().expect("save development selection baseline")
        }
    }

    fn save(&self) -> std::io::Result<()> {
        fs::create_dir_all(self.path.parent().unwrap())?;
        let tmp = self
            .path
            .with_extension(format!("{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&tmp)?;
        let row = json!({"state":self.state,"digest":digest(&self.state)});
        file.write_all(row.to_string().as_bytes())?;
        file.sync_all()?;
        drop(file);
        fs::rename(tmp, &self.path)
    }
}

#[test]
fn only_unambiguous_test_bodies_can_narrow_the_search() {
    let src = "mod cases { fn help() {} #[test] fn first_case() { help(); } #[test] fn next_case() { help(); } }";
    let (base, tests) = fragment(src);
    let (shared, edited) = fragment(&src.replacen("help();", "work();", 1));
    assert_eq!(shared, base);
    assert_ne!(tests["first_case"], edited["first_case"]);
    assert_eq!(tests["next_case"], edited["next_case"]);
    for other in [
        src.replace("fn help", "fn work"),
        src.replace("cases", "moved"),
        src.replace("fn first_case", "fn new_case"),
        src.replace("#[test]", "#[test] #[ignore]"),
        src.replace("help();", "\nhelp();"),
        src.replace("help();", "first_case();"),
        src.replace("help();", "impl Flag for T {}"),
        src.replace("help();", "define_impl!();"),
        src.replace("help();", "assert!(define_impl!());"),
        src.replace("help();", "assert_eq!({impl Flag for T {} 1}, 1);"),
        src.replace("help();", "assert!(#);"),
        src.replace("next_case", "first_case"),
        src.replace("help();", "("),
    ] {
        assert_ne!(fragment(&other).0, base);
    }
    let modules = BTreeSet::from(["xtask/src/maintenance_space.rs"]);
    assert!(local_module(
        &format!("{BASE}/workloads/maintenance_space/native.rs"),
        &modules
    ));
    assert!(!local_module(
        &format!("{BASE}/workloads/sqlite_baseline.rs"),
        &modules
    ));
}

#[test]
fn telemetry_is_not_a_selection_dependency_but_tool_overrides_require_a_full_pass() {
    let sample = |vars: &[(&str, &str)]| {
        environment(vars.iter().map(|&(key, value)| (key.into(), value.into())))
    };
    let ordinary = [
        ("CARGO_TARGET_DIR", "target"),
        ("CARGO_BUILD_JOBS", "2"),
        ("RUSTUP_TOOLCHAIN", "1.100.0"),
        ("RUSTC_WRAPPER", ""),
        ("CARGO_PROFILE_TEST_DEBUG", "0"),
        ("LD_LIBRARY_PATH", "/lib"),
        ("DYLD_FALLBACK_LIBRARY_PATH", "/lib"),
        ("WDB_PREVIEW_TARGET", "xtask::xtask"),
        ("WDB_R1_REPLAY", "linux-quota"),
    ];
    let base = sample(&ordinary);
    assert!(!base.1);
    assert_eq!(base.0.len(), ordinary.len());
    for enabled in ["1", "0"] {
        let mut timed = ordinary.to_vec();
        timed.push(("WDB_PREVIEW_TIMINGS", enabled));
        assert_eq!(sample(&timed), base);
    }
    assert_ne!(sample(&[("WDB_R1_REPLAY", "linux-quota")]), sample(&[]));
    for key in [
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTDOC",
        "CARGO_BUILD_RUSTC",
        "CARGO_BUILD_RUSTC_WRAPPER",
        "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER",
        "CARGO_BUILD_TARGET",
        "RUST_TARGET_PATH",
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER",
        "CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER",
        "CARGO_BUILD_RUSTFLAGS",
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CC",
        "TARGET_CXX",
        "AR_aarch64-apple-darwin",
    ] {
        assert!(sample(&[(key, "external")]).1, "{key}");
    }
}

#[test]
fn changed_dependencies_and_incomplete_snapshots_cannot_select_a_subset() {
    let dir = std::env::temp_dir().join(format!("r1-baseline-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("snapshot.json");
    let snapshot = |deps: &Value, first: &str, second: &str| Baseline {
        path: path.clone(),
        state: json!({"dependencies":digest(deps),"uncertain":false,"tests":{"f":{"one":hash(first),"two":hash(second)}}}),
    };
    let deps = json!({"source":0,"helper":0,"probe":0,"operator":0,"supervisor":0,
        "binding":0,"cargo":0,"rustc":0,"profile":0,"target":0,"partition":0,"env":0});
    let original = snapshot(&deps, "a", "b");
    let changed = snapshot(&deps, "c", "b");
    assert_eq!(changed.selection(), None);
    original.save().unwrap();
    assert_eq!(original.selection(), None);
    assert_eq!(changed.selection(), Some(Names::from(["one".into()])));
    let mut uncertain = snapshot(&deps, "c", "b");
    uncertain.state["uncertain"] = json!(true);
    assert_eq!(uncertain.selection(), None);
    uncertain.save().unwrap();
    assert_eq!(changed.selection(), None);
    original.save().unwrap();
    assert_eq!(
        snapshot(&deps, "c", "d").selection(),
        Some(Names::from(["one".into(), "two".into()]))
    );
    for key in deps.as_object().unwrap().keys() {
        let mut other = deps.clone();
        other[key] = json!(1);
        assert_eq!(snapshot(&other, "c", "b").selection(), None, "{key}");
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, "{").unwrap();
    assert!(changed.save().is_err());
    assert_eq!(changed.selection(), Some(Names::from(["one".into()])));
    fs::remove_file(tmp).unwrap();
    let mut corrupted = read(&path);
    corrupted["state"]["tests"]["f"]["one"] = json!("tampered");
    fs::write(&path, corrupted.to_string()).unwrap();
    assert_eq!(changed.selection(), None);
    for bad in ["", "{", "null", "[]"] {
        fs::write(&path, bad).unwrap();
        assert_eq!(changed.selection(), None);
    }
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn local_dependency_and_manifest_patch_must_resolve_to_tracked_packages() {
    let tmp = std::env::temp_dir().join(format!("r1-local-deps-{}", std::process::id()));
    fs::create_dir(&tmp).unwrap();
    let root = tmp.canonicalize().unwrap().join("app");
    for dir in [&root, &root.join("lib"), &tmp.join("external")] {
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(dir.join("src/lib.rs"), "").unwrap();
        fs::write(
            dir.join("Cargo.toml"),
            "[package]\nname='helper'\nversion='0.1.0'\nedition='2024'",
        )
        .unwrap();
    }
    let tracked = BTreeSet::from([
        "Cargo.toml",
        "src/lib.rs",
        "lib/Cargo.toml",
        "lib/src/lib.rs",
        "lib/build.rs",
    ]);
    let verify = |dependency: &str| {
        fs::write(root.join("Cargo.toml"), format!(
            "[workspace]\n[package]\nname='app'\nversion='0.1.0'\nedition='2024'\n[dependencies]\n{dependency}\n"
        )).unwrap();
        assert!(
            Command::new("cargo")
                .current_dir(&root)
                .args(["generate-lockfile", "--offline"])
                .status()
                .unwrap()
                .success()
        );
        local_graph(&root, "Cargo.toml", &tracked)
    };
    assert_eq!(verify("helper={path='lib'}"), Some(()));
    // The local dependency is still tracked, but now requests native linkage.
    fs::write(root.join("lib/build.rs"), "fn main() {}").unwrap();
    let lib = root.join("lib/Cargo.toml");
    let package = fs::read_to_string(&lib).unwrap();
    fs::write(&lib, format!("{package}\nlinks='sqlite3'\n")).unwrap();
    assert_eq!(verify("helper={path='lib'}"), None);
    fs::write(&lib, package).unwrap();
    assert_eq!(verify("helper={path='lib'}"), Some(()));
    assert_eq!(verify("helper={path='../external'}"), None);
    assert_eq!(
        verify("helper='=0.1.0'\n[patch.crates-io]\nhelper={path='../external'}"),
        None
    );
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn external_cargo_config_changes_and_unknown_dependencies_require_full_verification() {
    let root = std::env::temp_dir().join(format!("r1-cargo-config-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let home = root.join("home");
    fs::create_dir(&home).unwrap();
    let config = home.join("config.toml");
    let read = || cargo_configs(&root, &home);
    let empty = read();
    fs::write(&config, "[build]\njobs=2").unwrap();
    let initial = read();
    assert!(initial.is_some());
    assert_ne!(initial, empty);
    fs::write(&config, "[build]\njobs=3").unwrap();
    assert_ne!(initial, read());
    for safe in [
        "[alias]\nxtask = 'run --package xtask --target-dir target/xtask --'",
        "[source.mirror]\ngit = 'https://example.org/project.git'",
        "[build]\ntarget-dir = 'target'\njobs = 2",
    ] {
        fs::write(&config, safe).unwrap();
        assert!(read().is_some(), "{safe}");
    }
    for uncertain in [
        "include=['flags.toml']",
        "[build]\nrustc = 'compiler'",
        "build.rustc-wrapper = 'wrapper'",
        "build = { rustc-workspace-wrapper = 'wrapper' }",
        r#"build."rustc\u002dwrapper" = "wrapper""#,
        "build.target = 'custom.json'",
        "target.'cfg(unix)'.runner = 'runner'",
        "target.x86_64-unknown-linux-gnu.'linker' = 'linker'",
        "build.rustflags = ['-Clinker=external']",
        "[env]\nCC = 'external'",
        "[patch.crates-io]\nfoo = { path = '/tmp/foo' }",
        "patch.crates-io.foo.'path' = '/tmp/foo'",
        "[source.replacement]\ndirectory = '/tmp/vendor'",
        "[source.replacement]\nlocal-registry = '/tmp/registry'",
    ] {
        fs::write(&config, uncertain).unwrap();
        assert!(read().is_none(), "{uncertain}");
    }
    fs::remove_dir_all(&root).unwrap();
}
