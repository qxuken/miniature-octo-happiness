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
                    // An include can introduce additional external inputs.
                    if std::str::from_utf8(&bytes).ok()?.contains("include") {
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
    let vars: BTreeMap<_, _> = std::env::vars_os()
        .filter(|(key, _)| {
            let key = key.to_string_lossy();
            [
                "CARGO", "RUST", "WDB_", "WEEKEND_", "MACOSX", "SDKROOT", "CC", "CXX", "AR", "LD",
                "DYLD", "PATH", "TARGET", "HOST",
            ]
            .iter()
            .any(|s| key.starts_with(s))
        })
        .map(|(k, v)| (hash(k.as_encoded_bytes()), hash(v.as_encoded_bytes())))
        .collect();
    // Do not retain environment values or external configuration text.
    let home = std::env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|p| p.join(".cargo")));
    let configs = home.and_then(|home| {
        if ["RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"]
            .iter()
            .any(|k| std::env::var_os(k).is_some_and(|v| !v.is_empty()))
        {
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
            state: json!({"dependencies":digest(&deps),"tests":tests,"uncertain":deps["configs"].is_null()}),
        }
    }

    pub(super) fn selection(&self) -> Option<Names> {
        if self.state["uncertain"] == true {
            return None;
        }
        let bytes = fs::read(&self.path).ok()?;
        let cache: Value = serde_json::from_slice(&bytes).ok()?;
        let old = &cache["state"];
        if cache["digest"] != digest(old) || old["dependencies"] != self.state["dependencies"] {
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
fn changed_dependencies_and_incomplete_snapshots_cannot_select_a_subset() {
    let dir = std::env::temp_dir().join(format!("r1-baseline-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("snapshot.json");
    let snapshot = |deps: &Value, first: &str, second: &str| Baseline {
        path: path.clone(),
        state: json!({"dependencies":digest(deps),"tests":{"f":{"one":hash(first),"two":hash(second)}}}),
    };
    let deps = json!({"source":0,"helper":0,"probe":0,"operator":0,"supervisor":0,
        "binding":0,"cargo":0,"rustc":0,"profile":0,"target":0,"partition":0,"env":0});
    let original = snapshot(&deps, "a", "b");
    let changed = snapshot(&deps, "c", "b");
    assert_eq!(changed.selection(), None);
    original.save().unwrap();
    assert_eq!(original.selection(), None);
    assert_eq!(changed.selection(), Some(Names::from(["one".into()])));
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
    assert_ne!(initial, empty);
    fs::write(&config, "[build]\njobs=3").unwrap();
    assert_ne!(initial, read());
    fs::write(&config, "include=['flags.toml']").unwrap();
    assert!(read().is_none());
    fs::remove_dir_all(&root).unwrap();
}
