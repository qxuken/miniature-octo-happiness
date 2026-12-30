//! Test-only observations. Never edit the source checkout or run a database
//! deployment. A failed build or suite produces no eligible observation set.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, ops::Range, path::Path, process::Command};
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
};

type Fragments = BTreeMap<String, Vec<(Option<&'static str>, String)>>;

#[path = "trace/allocator_inputs.rs"]
mod allocator_inputs;
#[path = "trace/artifact_inputs.rs"]
mod artifact_inputs;
#[path = "trace/controller_inputs.rs"]
mod controller_inputs;
#[path = "trace/dispatch_inputs.rs"]
mod dispatch_inputs;
#[path = "trace/foreign_inputs.rs"]
mod foreign_inputs;
#[path = "trace/legacy_inputs.rs"]
mod legacy_inputs;
#[path = "trace/native_inputs.rs"]
mod native_inputs;
#[path = "trace/peer_inputs.rs"]
mod peer_inputs;
#[path = "trace/predicate_inputs.rs"]
mod predicate_inputs;
#[path = "trace/probe_inputs.rs"]
mod probe_inputs;
#[path = "trace/quota_inputs.rs"]
mod quota_inputs;
#[path = "trace/resource_inputs.rs"]
mod resource_inputs;
#[path = "trace/snapshot_inputs.rs"]
mod snapshot_inputs;
#[path = "trace/supervisor_inputs.rs"]
mod supervisor_inputs;
#[path = "trace/sync_inputs.rs"]
mod sync_inputs;
#[path = "trace/windows_inputs.rs"]
mod windows_inputs;

fn fixture_module(key: &str) -> (String, Option<&'static str>) {
    let (family, relative) = key.split_once('/').unwrap();
    let (relative, nested) = match (family, relative) {
        ("workloads", "supervise/unix.rs") => ("supervise.rs", Some("unix")),
        ("workloads", "maintenance_space/native.rs") => ("maintenance_space.rs", Some("native")),
        _ => (relative, None),
    };
    let file = match family {
        "artifacts" | "planning" | "workloads" => format!("xtask/src/{relative}"),
        "local" => relative.to_owned(),
        _ => panic!("unexpected fixture directory {family}"),
    };
    (file, nested)
}

// Discover only test fragments stored alongside the runner. Map a fragment
// to its original module without modifying the checkout or its source spans.
fn fixtures() -> &'static Fragments {
    static FILES: std::sync::OnceLock<Fragments> = std::sync::OnceLock::new();
    FILES.get_or_init(|| {
        let mut map = Fragments::new();
        let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let tracked = Command::new("git")
            .current_dir(&base)
            .args(["ls-files", "-z", "--", "."])
            .output()
            .unwrap();
        assert!(tracked.status.success() && !tracked.stdout.is_empty());
        for key in std::str::from_utf8(&tracked.stdout)
            .unwrap()
            .split_terminator('\0')
        {
            let path = base.join(key);
            assert!(
                path.symlink_metadata().unwrap().is_file()
                    && path.extension().is_some_and(|s| s == "rs"),
                "unexpected fixture {path:?}"
            );
            let (file, nested) = fixture_module(key);
            assert!(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../..")
                    .join(&file)
                    .is_file(),
                "missing module for {path:?}"
            );
            map.entry(file)
                .or_default()
                .push((nested, fs::read_to_string(path).unwrap()));
        }
        map
    })
}

fn fingerprint() -> String {
    let mut sha = Sha256::new();
    for input in [
        include_str!("trace.rs"),
        include_str!("trace/probes.rs"),
        include_str!("trace/check.rs"),
        include_str!("trace/checked.rs"),
        include_str!("trace/comparison.rs"),
        include_str!("trace/scope.rs"),
        include_str!("trace/peer_inputs.rs"),
        include_str!("trace/allocator_inputs.rs"),
        include_str!("trace/foreign_inputs.rs"),
        include_str!("trace/legacy_inputs.rs"),
        include_str!("trace/native_inputs.rs"),
        include_str!("trace/predicate_inputs.rs"),
        include_str!("trace/probe_inputs.rs"),
        include_str!("trace/artifact_inputs.rs"),
        include_str!("trace/controller_inputs.rs"),
        include_str!("trace/dispatch_inputs.rs"),
        include_str!("trace/snapshot_inputs.rs"),
        include_str!("trace/socket_checks.rs"),
        include_str!("trace/resource_inputs.rs"),
        include_str!("trace/quota_inputs.rs"),
        include_str!("trace/supervisor_inputs.rs"),
        include_str!("trace/sync_inputs.rs"),
        include_str!("trace/sync_actions.rs"),
        include_str!("trace/windows_inputs.rs"),
        include_str!("plan/catalog.rs"),
    ] {
        sha.update(input.as_bytes());
    }
    sha.update(serde_json::to_vec(fixtures()).unwrap());
    format!("{:x}", sha.finalize())
}

fn span(v: &Value) -> Range<usize> {
    v["start_byte"].as_u64().unwrap() as usize..v["end_byte"].as_u64().unwrap() as usize
}

#[derive(Default)]
struct Edits {
    wraps: Vec<(Range<usize>, String, String)>,
    sites: BTreeMap<(String, usize), usize>,
    binary: BTreeMap<(usize, usize), usize>,
}
impl Edits {
    fn surround(&mut self, range: Range<usize>, before: String, after: &str) {
        self.wraps.push((range, before, after.into()));
    }
    fn exclude(&mut self, region: Range<usize>) {
        self.wraps
            .retain(|(s, _, _)| s.start < region.start || s.end > region.end);
    }
    fn emit(&self, src: &str) -> String {
        let mut events = BTreeMap::<usize, Vec<(bool, usize, usize, &str)>>::new();
        for (i, (s, l, r)) in self.wraps.iter().enumerate() {
            events
                .entry(s.start)
                .or_default()
                .push((true, usize::MAX - s.end, i, l));
            events
                .entry(s.end)
                .or_default()
                .push((false, usize::MAX - s.start, usize::MAX - i, r));
        }
        let mut last = 0;
        let mut out = String::new();
        for (offset, mut entries) in events {
            out.push_str(&src[last..offset]);
            entries.sort_unstable();
            for (_, _, _, insert) in entries {
                out.push_str(insert);
            }
            last = offset;
        }
        out.push_str(&src[last..]);
        out
    }
    fn at(&self, kind: &str, pos: usize) -> Option<usize> {
        self.sites.get(&(kind.into(), pos)).copied()
    }
    fn add(&mut self, id: usize, d: &Value) {
        let pos = span(&d["location"]);
        let inputs = d["conditions"].as_array().unwrap();
        let kind = d["kind"].as_str().unwrap();
        self.sites.insert((kind.into(), pos.start), id);
        if kind.starts_with("short_circuit_") {
            self.binary.insert((pos.start, pos.end), id);
        }
        match kind {
            "try_propagation" => self.surround(
                span(&inputs[0]),
                format!("crate::__r1::residual({id},"),
                ")",
            ),
            "for_iteration" => {
                self.surround(span(&inputs[0]), format!("crate::__r1::items({id},"), ")")
            }
            "if" | "while" | "short_circuit_and" | "short_circuit_or" | "match_guard" => {
                if inputs.len() > 15
                    || inputs.iter().any(|c| {
                        c["source"]
                            .as_str()
                            .unwrap()
                            .trim_start()
                            .starts_with("let ")
                    })
                {
                    return;
                }
                if inputs.len() == 1 {
                    self.surround(
                        span(&inputs[0]),
                        format!("crate::__r1::verdict({id},0,"),
                        ")",
                    );
                }
            }
            _ => {}
        }
    }
    fn collect<'a>(node: &'a syn::Expr, leaves: &mut Vec<&'a syn::Expr>) {
        match node {
            syn::Expr::Binary(x) if matches!(x.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) => {
                Self::collect(&x.left, leaves);
                Self::collect(&x.right, leaves);
            }
            syn::Expr::Paren(p) => Self::collect(&p.expr, leaves),
            syn::Expr::Group(p) => Self::collect(&p.expr, leaves),
            _ => leaves.push(node),
        }
    }

    // With a single binding and a parenthesized Boolean RHS, the number
    // of successful operands cannot describe the skipped OR branches.
    // Preserve the let and evaluate the original leaves in place. Only
    // record completed decisions, including failed pattern matches.
    fn guarded_binding(
        &mut self,
        branch: &syn::ExprIf,
        id: usize,
        binding: &syn::ExprLet,
        rhs: &syn::Expr,
    ) {
        let mut leaves = vec![];
        Self::collect(rhs, &mut leaves);
        if !(1..=14).contains(&leaves.len())
            || leaves.iter().any(|x| matches!(x, syn::Expr::Let(_)))
        {
            return;
        }
        // Atom zero starts false (2) and becomes true (4) only after
        // a successful binding. The Boolean RHS fills the higher bits.
        let row = format!("__r1_guard_{id}");
        self.surround(
            branch.span().byte_range(),
            format!("{{let {row}=::std::cell::Cell::new(2u32);"),
            "}",
        );
        self.surround(
            binding.span().byte_range(),
            String::new(),
            &format!(" && {{{row}.set(4);true}}"),
        );
        for (n, leaf) in leaves.into_iter().enumerate() {
            self.surround(
                leaf.span().byte_range(),
                format!("crate::__r1::atom(&{row},{},", n + 1),
                ")",
            );
        }
        let pos = branch.cond.span().byte_range();
        let hits = |outcome: bool| {
            let mut hits = format!("crate::__r1::verdict({id},{row}.get(),{outcome});");
            if let Some(site) = self.binary.get(&(pos.start, pos.end)) {
                hits.push_str(&format!(
                    "crate::__r1::verdict({site},{row}.get(),{outcome});"
                ));
            }
            if let Some(site) = self.at("pattern_test", binding.let_token.span.byte_range().start) {
                hits.push_str(&format!(
                    "crate::__r1::hit({site},u32::from({row}.get() & 4 != 0));"
                ));
            }
            hits
        };
        let then = format!("{{{}", hits(true));
        let otherwise = format!("{{{}", hits(false));
        if let Some((_, other)) = &branch.else_branch {
            self.surround(branch.then_branch.span().byte_range(), then, "}");
            self.surround(other.span().byte_range(), otherwise, "}");
        } else {
            self.surround(
                branch.then_branch.span().byte_range(),
                then,
                &format!("}}else{otherwise}}}"),
            );
        }
    }
    // In an && chain the number of successful operands identifies the
    // first false operand. Record it only on branch entry: a ? or return
    // in the condition never enters either branch. Keep bindings in place.
    fn let_chain(&mut self, branch: &syn::ExprIf, id: usize) {
        use syn::{BinOp, Expr};
        fn flatten<'a>(e: &'a Expr, parts: &mut Vec<&'a Expr>, prefixes: &mut Vec<Range<usize>>) {
            if let Expr::Binary(b) = e
                && matches!(b.op, BinOp::And(_))
            {
                flatten(&b.left, parts, prefixes);
                parts.push(&b.right);
                prefixes.push(e.span().byte_range());
            } else {
                parts.push(e);
            }
        }
        let mut parts = vec![];
        let mut prefixes = vec![];
        flatten(&branch.cond, &mut parts, &mut prefixes);
        if let [Expr::Let(binding), rhs @ Expr::Paren(_)] = parts.as_slice() {
            return self.guarded_binding(branch, id, binding, rhs);
        }
        if !(2..=15).contains(&parts.len())
            || !parts.iter().any(|p| matches!(p, Expr::Let(_)))
            // Parenthesized Boolean subtrees have a different mask.
            || parts.iter().any(|p| matches!(p, Expr::Paren(_) | Expr::Group(_) | Expr::Binary(syn::ExprBinary{op:BinOp::And(_) | BinOp::Or(_),..})))
        {
            return;
        }
        let count = format!("__r1_passed_{id}");
        self.surround(
            branch.span().byte_range(),
            format!("{{let {count}=::std::cell::Cell::new(0usize);"),
            "}",
        );
        let mut hits = format!("crate::__r1::chain({id},{},{count}.get());", parts.len());
        for (i, part) in parts.iter().enumerate() {
            self.surround(
                part.span().byte_range(),
                String::new(),
                &format!(" && {{{count}.set({});true}}", i + 1),
            );
            if let Expr::Let(p) = part
                && let Some(site) = self.at("pattern_test", p.let_token.span.byte_range().start)
            {
                hits.push_str(&format!("crate::__r1::pattern({site},{i},{count}.get());"));
            }
        }
        for (i, prefix) in prefixes.into_iter().enumerate() {
            if let Some(site) = self.binary.get(&(prefix.start, prefix.end)) {
                hits.push_str(&format!(
                    "crate::__r1::chain({site},{},{count}.get());",
                    i + 2
                ));
            }
        }
        let then = format!("{{{hits}");
        if let Some((_, other)) = &branch.else_branch {
            self.surround(branch.then_branch.span().byte_range(), then, "}");
            self.surround(other.span().byte_range(), format!("{{{hits}"), "}");
        } else {
            self.surround(
                branch.then_branch.span().byte_range(),
                then,
                &format!("}}else{{{hits}}}"),
            );
        }
    }
    fn compound(&mut self, site: Option<usize>, expr: &syn::Expr) {
        let Some(id) = site else { return };
        let mut leaves = vec![];
        Self::collect(expr, &mut leaves);
        if !(2..=15).contains(&leaves.len())
            || leaves.iter().any(|a| matches!(a, syn::Expr::Let(_)))
        {
            return;
        }
        let row = format!("__r1_{id}");
        self.surround(
            expr.span().byte_range(),
            format!("{{let {row}=::std::cell::Cell::new(0u32);let __result="),
            &format!(";crate::__r1::verdict({id},{row}.get(),__result)}}"),
        );
        for (n, leaf) in leaves.into_iter().enumerate() {
            self.surround(
                leaf.span().byte_range(),
                format!("crate::__r1::atom(&{row},{n},"),
                ")",
            );
        }
    }
}
impl<'ast> Visit<'ast> for Edits {
    fn visit_expr(&mut self, e: &'ast syn::Expr) {
        match e {
            syn::Expr::If(x) => {
                let at = x.if_token.span.byte_range().start;
                if let Some(id) = self.at("if", at) {
                    self.let_chain(x, id);
                }
                self.compound(self.at("if", at), &x.cond);
                if let syn::Expr::Let(p) = &*x.cond {
                    let sites = [
                        self.at("if", at),
                        self.at("pattern_test", p.let_token.span.byte_range().start),
                    ];
                    let hits = |outcome: usize| {
                        sites
                            .iter()
                            .flatten()
                            .map(|id| format!("crate::__r1::hit({id},{outcome});"))
                            .collect::<String>()
                    };
                    if sites.iter().any(Option::is_some) {
                        let then = format!("{{{}", hits(1));
                        if let Some((_, otherwise)) = &x.else_branch {
                            self.surround(x.then_branch.span().byte_range(), then, "}");
                            self.surround(
                                otherwise.span().byte_range(),
                                format!("{{{}", hits(0)),
                                "}",
                            );
                        } else {
                            self.surround(
                                x.then_branch.span().byte_range(),
                                then,
                                &format!("}}else{{{}}}", hits(0)),
                            );
                        }
                    }
                }
            }
            syn::Expr::While(x) => {
                let site = self.at("while", x.while_token.span.byte_range().start);
                self.compound(site, &x.cond);
                // These Option loops bind every Some. Record the actual pop or
                // next result, so break/return never supplies an exhaustion.
                if let syn::Expr::Let(p) = &*x.cond
                    && let syn::Pat::TupleStruct(t) = &*p.pat
                    && t.path.is_ident("Some")
                    && t.elems.len() == 1
                    && let syn::Pat::Ident(name) = &t.elems[0]
                    && name.subpat.is_none()
                    && name.by_ref.is_none()
                    && matches!(
                        name.ident.to_string().as_str(),
                        "arg" | "parent" | "v" | "key"
                    )
                {
                    for id in [
                        site,
                        self.at("pattern_test", p.let_token.span.byte_range().start),
                    ]
                    .into_iter()
                    .flatten()
                    {
                        self.surround(
                            p.expr.span().byte_range(),
                            format!("crate::__r1::residual({id},"),
                            ")",
                        );
                    }
                }
            }
            syn::Expr::Match(x) => {
                if let Some(id) = self.at("match", x.match_token.span.byte_range().start) {
                    for (n, arm) in x.arms.iter().enumerate() {
                        self.surround(
                            arm.body.span().byte_range(),
                            format!("{{crate::__r1::hit({id},{n});"),
                            "}",
                        );
                    }
                }
            }
            syn::Expr::Binary(x) if matches!(x.op, syn::BinOp::And(_) | syn::BinOp::Or(_)) => {
                let pos = e.span().byte_range();
                self.compound(self.binary.get(&(pos.start, pos.end)).copied(), e);
            }
            _ => {}
        }
        visit::visit_expr(self, e);
    }
    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == "pre_exec" {
            // No recording, locks, or allocations between fork and exec.
            self.exclude(call.span().byte_range());
        } else {
            visit::visit_expr_method_call(self, call);
        }
    }
    fn visit_item_fn(&mut self, f: &'ast syn::ItemFn) {
        if f.sig.constness.is_none() {
            visit::visit_item_fn(self, f);
        } else {
            self.exclude(f.span().byte_range());
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'ast syn::ImplItemFn) {
        if f.sig.constness.is_none() {
            visit::visit_impl_item_fn(self, f);
        } else {
            self.exclude(f.span().byte_range());
        }
    }
    fn visit_local(&mut self, local: &'ast syn::Local) {
        if let Some(id) = self.at("let_else", local.let_token.span.byte_range().start)
            && let Some((_, otherwise)) = local.init.as_ref().and_then(|i| i.diverge.as_ref())
        {
            self.surround(
                otherwise.span().byte_range(),
                format!("{{crate::__r1::hit({id},0);"),
                "}",
            );
            self.surround(
                local.span().byte_range(),
                String::new(),
                &format!("crate::__r1::hit({id},1);"),
            );
        }
        visit::visit_local(self, local);
    }
    fn visit_arm(&mut self, a: &'ast syn::Arm) {
        if let Some((_, g)) = &a.guard {
            self.compound(self.at("match_guard", g.span().byte_range().start), g);
        }
        visit::visit_arm(self, a);
    }
}

fn inline_end(src: &str, name: &str) -> usize {
    let parsed = syn::parse_file(src).unwrap();
    let mut modules = parsed.items.iter().filter_map(|item| match item {
        syn::Item::Mod(m) if m.ident == name => Some(
            m.content
                .as_ref()
                .unwrap()
                .0
                .span
                .close()
                .byte_range()
                .start,
        ),
        _ => None,
    });
    let at = modules.next().expect("missing inline module");
    assert!(modules.next().is_none());
    at
}

#[test]
fn nested_tests_cannot_move_inventoried_code() {
    let src = "mod native { fn first() { if true {} } } fn last(){ if true {} }";
    let at = inline_end(src, "native");
    assert_eq!(&src[at..], "} fn last(){ if true {} }");
}

// Feed private pressure transcripts to the APFS controller only. Keep the
// actual native helpers, the ignored native ballast test and all spans intact.
fn maintenance_transcript(src: &str) -> String {
    let (helpers, controller) = src.split_once("    fn headroom(").unwrap();
    let mut out = controller.to_owned();
    for (from, to, count) in [
        (
            "macos_volume::with_volume(",
            "offline_disk::with_volume(",
            1,
        ),
        ("macos_volume::remount(", "offline_disk::remount(", 2),
        (
            "macos_volume::host_volume(",
            "offline_disk::host_volume(",
            1,
        ),
        ("bounded_fill(data,", "fixture_fill(data,", 5),
        ("free_space(data)", "fixture_fs(data)", 4),
    ] {
        assert_eq!(from.len(), to.len());
        assert_eq!(out.matches(from).count(), count, "{from}");
        out = out.replace(from, to);
    }
    // The trailing public re-export is outside the inline module.
    let body = out.split_once("pub use native::bounded_fill;").unwrap().0;
    for native in ["macos_volume::", "bounded_fill", "free_space"] {
        assert!(!body.contains(native), "unadapted {native}");
    }
    // Only the scripted workloads supply command replies. The other
    // maintenance fixtures still execute the original bounded process call.
    assert_eq!(helpers.matches("let report = call(").count(), 1);
    let helpers = helpers.replace("let report = call(", "let report = feed(");
    format!("{helpers}    fn headroom({out}")
}

#[test]
fn maintenance_adapter_requires_the_exact_controller_calls() {
    let src = include_str!("../../../xtask/src/maintenance_space.rs");
    let out = maintenance_transcript(src);
    assert_eq!(out.len(), src.len());
    assert_eq!(out.find("fn run("), src.find("fn run("));
    assert_eq!(out.matches("offline_disk::remount(").count(), 2);
    assert_eq!(out.matches("let report = feed(").count(), 1);
    let stale = src.replacen("macos_volume::remount(", "changed::remount(", 1);
    assert!(std::panic::catch_unwind(|| maintenance_transcript(&stale)).is_err());
}

// Substitute individual external inputs only in disposable test copies.
// Pad at the end so even the final '?' stays at its original offset.
fn offline_inputs(file: &str, src: &str) -> String {
    let inputs: &[(&str, &str, usize)] = match file {
        "tests/support/allocator.rs" => return allocator_inputs::adapt(src),
        "fuzz/src/foreign.rs" => return foreign_inputs::adapt(src),
        "tools/resource-envelope/build.rs" => &[
            ("env!(\"CARGO_MANIFEST_DIR\")", "&archived::manifest()", 1),
            ("println!", "m::out!", 3),
        ],
        "examples/native_faults.rs" if cfg!(unix) => return native_inputs::adapt(src),
        "tools/quota/fixture.rs" if cfg!(unix) => return native_inputs::quota(src),
        "fuzz/src/peer.rs" => &[("protocol::command(", "recorded::command(", 2)],
        "fuzz/src/registers.rs" => &[("reopen(&mut databases", "reload(&mut databases", 3)],
        "fuzz/src/operations.rs" => &[
            ("destination.arm(", "destination.set(", 2),
            (".crash(if power", ".reset(if power", 1),
        ],
        "fuzz/src/history.rs" => &[
            ("target.arm(step, fault)", "target.set(step, fault)", 1),
            (".crash(if power", ".reset(if power", 1),
        ],
        "fuzz/src/derive.rs" => &[(
            "syn::parse2::<syn::File>(output)",
            "sxt::parse2::<syn::File>(output)",
            1,
        )],
        "fuzz/src/coordinator.rs" => &[
            (
                "protocol::handle(&mut db, command)",
                "recorder::handle(&mut db, command)",
                1,
            ),
            (
                "sequenced::handle(&mut db, &command)",
                "recorder::ordered(&mut db, &command)",
                1,
            ),
            ("sequenced::admit(&db)", "recorder::admit(&db)", 1),
        ],
        "xtask/src/artifact_trace.rs"
        | "xtask/src/abi.rs"
        | "xtask/src/delivered_faults.rs"
        | "xtask/src/study_upgrade.rs"
        | "xtask/src/delivery.rs"
        | "xtask/src/delivery_matrix.rs"
        | "xtask/src/r1_plan/qualify/dispatch/capture.rs"
        | "xtask/src/r1_plan/qualify/worker.rs"
        | "xtask/src/c_sanitizers.rs"
        | "xtask/src/trace_process.rs"
        | "xtask/src/toolchain.rs"
        | "xtask/src/coverage.rs"
        | "xtask/src/mutations/preview.rs"
            if cfg!(unix) =>
        {
            return artifact_inputs::adapt(file, src);
        }
        "tools/resource-envelope/src/resilience.rs" if cfg!(unix) => {
            return resource_inputs::namespace(src);
        }
        "xtask/src/apfs_exhaustion.rs" if cfg!(target_os = "macos") => &[
            ("maintenance_space::bounded_fill,", "", 1),
            ("trace_process::{call, write_proof},", "", 1),
        ],
        "xtask/src/macos_volume.rs" if cfg!(target_os = "macos") => &[
            ("trace_process::{call, execute},", "", 1),
            ("fn stat(path:", "fn real(path:", 1),
        ],
        "xtask/src/monthly_workload.rs" | "xtask/src/resource_campaign.rs" if cfg!(unix) => {
            return resource_inputs::adapt(file, src);
        }
        // The verifier is nested in main. In unit-test builds call
        // it with a small database before reaching native maintenance.
        "examples/storage_lifecycle.rs" => &[(
            r#"let directory = PathBuf::from(
        std::env::args_os()
            .nth(1)
            .expect("provide a new output directory"),
    );"#,
            "#[cfg(test)] return tests_local::run(verify); #[allow(unreachable_code)] let directory = PathBuf::from(lifecycle_argument());",
            1,
        )],
        "examples/recovery_scale.rs" => {
            &[("[1000, 2000, 4000, 8000, 16000]", "[1, 2, 4, 8, 16]", 1)]
        }
        "tools/monthly_workload.rs" => &[
            ("std::env::args()", "fixture_args()", 1),
            ("std::process::exit(70)", "interrupted()", 1),
        ],
        "examples/rust_package/src/main.rs" | "tools/serialization-scale/src/main.rs" => {
            &[("std::env::args()", "fixture_args()", 1)]
        }
        "xtask/src/supervise.rs" if cfg!(unix) => return supervisor_inputs::adapt(src),
        "xtask/src/interactive.rs" if cfg!(unix) => return supervisor_inputs::interactive(src),
        "xtask/src/probe.rs" if cfg!(unix) => return probe_inputs::adapt(src),
        "xtask/src/support.rs" if cfg!(unix) => {
            return artifact_inputs::adapt(file, &supervisor_inputs::capture(src));
        }
        "xtask/src/quota_guest.rs" | "xtask/src/quota_host.rs" | "xtask/src/quota_writeback.rs"
            if cfg!(target_os = "linux") =>
        {
            return quota_inputs::adapt(file, src);
        }
        "xtask/src/mutations_windows.rs" if cfg!(unix) => &[
            (
                "parse_inventory(COORDINATOR_CASES)",
                "parse_local_set(COORDINATOR_CASES)",
                1,
            ),
            (
                "parse_inventory(include_str!",
                "parse_local_set(include_str!",
                1,
            ),
            (r#"println!("{}", case.name);"#, "list_case(&case.name);", 1),
            (
                "#[cfg(windows)]\n    if report.stopped",
                "#[cfg(test)]   \n    if report.stopped",
                1,
            ),
            (
                "#[cfg(windows)]\nfn invoke(",
                "#[cfg(test)]   \nfn invoke(",
                1,
            ),
            (
                "#[cfg(windows)]\npub(super) fn run(",
                "#[cfg(test)]   \npub(super) fn run(",
                1,
            ),
            ("crate::trace_process::run(", "offline::reply(", 1),
            (
                "crate::trace_process::write_proof(",
                "offline::write_proof(",
                5,
            ),
        ],
        "xtask/src/faults.rs" => &[
            (r#"cfg!(target_os = "linux")"#, "simulated::linux()", 1),
            (
                r#"Path::new("/seed/package")"#,
                r#"&run.root.join("package")"#,
                1,
            ),
            (
                r#"Path::new("/seed/inputs")"#,
                r#"&run.root.join("inputs")"#,
                1,
            ),
            ("env::vars()", "vars()", 1),
            ("supervise::run(&request)", "simulated::run(&request)", 2),
            (
                r#"PathBuf::from("/faults/case")"#,
                r#"output.join("private-case")"#,
                1,
            ),
        ],
        "xtask/src/package.rs" => &[("run.task([", "run.mock([", 1)],
        "xtask/src/msrv.rs" if cfg!(unix) => &[
            (
                "#[cfg(windows)]\nfn run_trace(",
                "#[cfg(test)]   \nfn win_trace(",
                1,
            ),
            ("std::env::current_exe()", "fixture_task(&run.root)", 1),
            (
                "crate::macos_volume::host_volume(runtime.path())",
                "offline_volume(runtime.path())",
                1,
            ),
        ],
        _ => return src.to_owned(),
    };
    let mut out = src.to_owned();
    for &(from, to, count) in inputs {
        assert_eq!(out.matches(from).count(), count, "{file}: {from}");
        assert!(to.len() <= from.len());
        out = out.replace(from, &format!("{to:width$}", width = from.len()));
    }
    assert_eq!(src.len(), out.len());
    out
}

#[test]
#[cfg(target_os = "macos")]
fn apfs_transcripts_own_all_commands_and_ballast_inputs() {
    for (file, src, calls) in [
        (
            "xtask/src/macos_volume.rs",
            include_str!("../../../xtask/src/macos_volume.rs"),
            ["trace_process::{call, execute},", "fn stat(path:"],
        ),
        (
            "xtask/src/apfs_exhaustion.rs",
            include_str!("../../../xtask/src/apfs_exhaustion.rs"),
            [
                "maintenance_space::bounded_fill,",
                "trace_process::{call, write_proof},",
            ],
        ),
    ] {
        let out = offline_inputs(file, src);
        assert!(out.match_indices('?').eq(src.match_indices('?')));
        for call in calls {
            assert!(!out.contains(call));
            let changed = src.replacen(call, "changed", 1);
            assert!(std::panic::catch_unwind(|| offline_inputs(file, &changed)).is_err());
        }
    }
}

#[test]
#[cfg(unix)]
fn windows_mutations_route_every_command_and_proof_to_the_transcript() {
    let src = include_str!("../../../xtask/src/mutations_windows.rs");
    let adapt = |s| offline_inputs("xtask/src/mutations_windows.rs", s);
    let out = adapt(src);
    assert_eq!(out.len(), src.len());
    assert_eq!(out.find("let result = "), src.find("let result = "));
    for call in [
        "#[cfg(windows)]\n    if report.stopped",
        "crate::trace_process::run(",
        "crate::trace_process::write_proof(",
    ] {
        assert!(!out.contains(call));
        let changed = src.replacen(call, "changed(", 1);
        assert!(
            std::panic::catch_unwind(|| offline_inputs("xtask/src/mutations_windows.rs", &changed))
                .is_err()
        );
    }
}

#[test]
fn offline_faults_redirect_both_dispatches_and_the_full_volume_path() {
    let src = include_str!("../../../xtask/src/faults.rs");
    let adapt = |s| offline_inputs("xtask/src/faults.rs", s);
    let out = adapt(src);
    assert_eq!(out.matches("simulated::run(&request)").count(), 2);
    assert!(!out.contains("supervise::run("));
    assert!(!out.contains("/faults/case"));
    assert!(!out.contains("env::vars()"));
    assert_eq!(out.find("let exercise_pid"), src.find("let exercise_pid"));
    for needle in [
        "supervise::run(",
        "/faults/case",
        "env::vars()",
        "/seed/package",
        "/seed/inputs",
        r#"cfg!(target_os = "linux")"#,
    ] {
        let changed = src.replacen(needle, "changed", 1);
        assert!(
            std::panic::catch_unwind(|| offline_inputs("xtask/src/faults.rs", &changed)).is_err()
        );
    }
}

#[cfg(unix)]
#[test]
fn consumer_and_controller_boundaries_reject_stale_inputs() {
    for (file, input) in [
        ("tools/resource-envelope/build.rs", "println!"),
        ("xtask/src/check.rs", "std::env::current_exe()"),
        ("xtask/src/check.rs", "println!(\n            \"{}\","),
        ("xtask/src/mutations.rs", "println!(\"{}\", c.name);"),
        (
            "xtask/src/mutations_windows.rs",
            "parse_inventory(COORDINATOR_CASES)",
        ),
        (
            "xtask/src/mutations_windows.rs",
            "parse_inventory(include_str!",
        ),
        (
            "xtask/src/mutations_windows.rs",
            r#"println!("{}", case.name);"#,
        ),
        (
            "xtask/src/delivered_faults.rs",
            "validate(&row, mode as u32)",
        ),
        (
            "xtask/src/delivered_faults.rs",
            "validate(&bad, mode as u32)",
        ),
        ("xtask/src/delivered_faults.rs", "combine(&a, &b, 1)"),
        ("xtask/src/study_upgrade.rs", "fs::remove_dir_all(&runtime)"),
        ("xtask/src/main.rs", "Cli::parse()"),
        ("xtask/src/main.rs", "std::process::exit(1)"),
        ("xtask/src/main.rs", "run.capture("),
        ("tools/atomic-model/src/main.rs", "std::env::args()"),
        ("tools/atomic-model/src/budget.rs", "std::env::args()"),
        ("xtask/src/fuzz.rs", r#"cfg!(target_os = "linux")"#),
        (
            "tools/replica-progress-fixture/src/main.rs",
            "std::env::args()",
        ),
        (
            "tools/decision-inventory/src/discovery.rs",
            r#"Command::new("cargo")"#,
        ),
        ("tools/sqlite-baseline/src/main.rs", "std::env::var("),
        ("tools/sqlite-baseline/src/sqlite.rs", "std::env::args_os()"),
    ] {
        let path = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .join(file);
        let src = fs::read_to_string(path).unwrap();
        let out = fixture_source(file, &src, &Value::Null);
        assert!(syn::parse_file(&out).is_ok(), "{file}");
        let prefix = &out[..src.len()];
        for token in ["?", "\n", "match ", "if ", "for "] {
            assert!(
                src.match_indices(token).eq(prefix.match_indices(token)),
                "{file} {token}"
            );
        }
        let stale = src.replacen(input, "changed", 1);
        assert!(std::panic::catch_unwind(|| fixture_source(file, &stale, &Value::Null)).is_err());
    }
}

// Preserve all decision locations. The normal plan suite exercises
// the catalog fixtures without instrumentation.
fn fixture_source(file: &str, src: &str, inv: &Value) -> String {
    let mut out = windows_inputs::adapt(file, src)
        .or_else(|| peer_inputs::adapt(file, src))
        .or_else(|| snapshot_inputs::adapt(file, src))
        .or_else(|| predicate_inputs::adapt(file, src))
        .unwrap_or_else(|| offline_inputs(file, src));
    out = controller_inputs::adapt(file, &out);
    out = dispatch_inputs::adapt(file, out);
    if cfg!(unix) {
        out = sync_inputs::adapt(file, out);
        out = legacy_inputs::adapt(file, out);
    }
    if cfg!(target_os = "macos") && file == "xtask/src/maintenance_space.rs" {
        out = resource_inputs::pressure(&maintenance_transcript(src));
        out = windows_inputs::quota_transcript(&out);
        out.push_str("\n#[cfg(test)] const PRIVATE_TRANSCRIPT: () = ();\n");
    }
    let mut replace = |input: &str, replacement: &str| {
        assert_eq!(out.matches(input).count(), 1, "{file} {input}");
        assert!(replacement.len() <= input.len());
        out = out.replace(input, &format!("{replacement:width$}", width = input.len()));
    };
    match file {
        "tools/atomic-model/src/main.rs" | "tools/atomic-model/src/budget.rs" => {
            replace("std::env::args()", "model_args()")
        }
        "xtask/src/main.rs" if cfg!(unix) => {
            replace("Cli::parse()", "dry_cli()");
            replace("std::process::exit(1)", "dry_exit(1)");
            replace("run.capture(", "run.tracked(");
        }
        "xtask/src/check.rs" if cfg!(unix) => {
            replace("std::env::current_exe()", "tests_artifacts::tool()");
            replace("println!(\n            \"{}\",", "planned( \n");
        }
        "xtask/src/mutations.rs" if cfg!(unix) => {
            replace("println!(\"{}\", c.name);", "listed(&c.name);")
        }
        "xtask/src/fuzz.rs" if cfg!(unix) => {
            replace(r#"cfg!(target_os = "linux")"#, "tests_artifacts::linux()");
            replace("let lock_changed = sha(", "let lock_changed = pin(");
        }
        "tools/replica-progress-fixture/src/main.rs" => {
            replace("std::env::args()", "fixture_args()");
            replace(
                "#[cfg(windows)]\n        \"keygen\"",
                "#[cfg(test)]   \n        \"keygen\"",
            );
            replace("credentials::keygen(", "tests_local::record(");
        }
        // Only these two constant methods are called exclusively at runtime.
        // Permit instrumentation inside the unchanged match in private copies.
        "xtask/src/maintenance_space.rs" => {
            replace("const fn errno(self)", "      fn errno(self)");
        }
        "xtask/src/windows_volume.rs" => {
            replace("const fn bytes(self)", "      fn bytes(self)");
        }
        "xtask/src/monthly_workload.rs" if cfg!(unix) => {
            replace("libc::RUSAGE_CHILDREN", "rss_selector()");
            replace(r#"if cfg!(target_os = "macos")"#, "if rss_in_bytes()");
        }
        "xtask/src/serialization_scale.rs" | "xtask/src/study_upgrade.rs" if cfg!(unix) => {
            replace(r#"if cfg!(target_os = "linux")"#, "if crate::linux_args()");
        }
        "xtask/src/resource_campaign.rs" if cfg!(unix) => {
            // Vary only command construction inputs, never the OS
            // assumptions of the namespace oracle or real build tools.
            replace(
                r#"let filesystem = if cfg!(target_os = "linux")"#,
                "let filesystem = if crate::linux_args()",
            );
            replace(r#"if cfg!(target_os = "macos")"#, "if !crate::linux_args()");
            replace(r#"if cfg!(target_os = "linux")"#, "if crate::linux_args()");
        }
        "tools/decision-inventory/src/discovery.rs" => {
            replace("fs::symlink_metadata(&lock)", "tests_local::probe(&lock)");
            replace(r#"Command::new("cargo")"#, "tests_local::cargo()")
        }
        "tools/decision-inventory/src/review.rs" => replace(
            "name.clone(), read(root, name)?",
            "name.clone(), late(root, name)?",
        ),
        "tools/sqlite-baseline/src/main.rs" | "tools/sqlite-baseline/src/sqlite.rs" => {
            if file.ends_with("/main.rs") {
                replace("std::env::args()", "sim::args()");
                replace("std::env::var(", "sim::var(");
            } else {
                replace("std::env::args_os()", "sim::args_os()");
            }
            replace("println!", "record!");
            assert_eq!(out.len(), src.len());
            out.push('\n');
            out.push_str(include_str!("trace/comparison.rs"));
        }
        _ => {}
    }
    if file == "tools/decision-inventory/src/main.rs" {
        // Unit tests cannot set argv. Swap only the iterator source in
        // the disposable CLI, leaving all parsing and error handling intact.
        let input = "env::args()";
        let replacement = "cli::args()";
        assert_eq!(input.len(), replacement.len());
        assert_eq!(src.matches(input).count(), 1);
        out = src.replace(input, replacement);
        out.push_str("\n#[cfg(test)] mod catalog {\n");
        out.push_str(include_str!("plan/catalog.rs"));
        out.push_str("\npub(super) fn sample(label: &str) -> (impl Drop, PathBuf) { let s=Source::new(label); s.catalog(&[\"Cargo.toml\"]); let root=s.0.clone(); (s,root) }\n");
        out.push_str("\n}\n");
    }
    if matches!(
        file,
        "examples/storage_lifecycle.rs"
            | "examples/recovery_scale.rs"
            | "tools/incident-recovery/src/main.rs"
            | "tools/resource-envelope/src/compound.rs"
            | "tools/resource-envelope/src/breadth.rs"
            | "tools/resource-envelope/src/resilience.rs"
            | "tools/resource-envelope/src/space.rs"
            | "fuzz/src/coordinator.rs"
            | "fuzz/src/crash.rs"
            | "fuzz/src/image.rs"
            | "fuzz/src/operations.rs"
            | "fuzz/src/peer.rs"
            | "fuzz/src/snapshot.rs"
            | "fuzz/src/registers.rs"
            | "fuzz/src/schedule.rs"
            | "fuzz/src/adversarial.rs"
            | "fuzz/src/typed.rs"
            | "fuzz/src/values.rs"
            | "fuzz/src/crdt.rs"
            | "fuzz/src/namespace.rs"
            | "fuzz/src/history.rs"
            | "tools/monthly_workload.rs"
    ) {
        out = count_checks(&out);
    }
    if let Some(fragments) = fixtures().get(file) {
        for (nested, fragment) in fragments {
            if let Some(name) = nested {
                let at = inline_end(src, name);
                // Only trailing exports and tests may move. Refuse to shift any site.
                for d in inv["decisions"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|d| d["location"]["file"] == file)
                {
                    for loc in
                        std::iter::once(&d["location"]).chain(d["conditions"].as_array().unwrap())
                    {
                        assert!(span(loc).end <= at, "fixture would move {}", d["id"]);
                    }
                }
                out.insert_str(at, &format!("\n{fragment}\n"));
                if file == "xtask/src/supervise.rs" && *name == "unix" {
                    out.insert_str(at, &supervisor_inputs::native_setup(src));
                }
                continue;
            }
            out.push('\n');
            out.push_str(fragment);
            out.push('\n');
        }
    }
    out
}

const FUZZ: &str = "weekend-db-fuzz::weekend_db_fuzz";
const BUILD_DRIVER: &str = "weekend-resource-envelope::build-script-build";
const DRIVER_TEST: &str = "tools/resource-envelope/tests/archived_engine.rs";
const DERIVES: &str = "crates/weekend-db-macros/src/";
const REPLACEMENT: &str = "src/storage/replacement.rs";
const PRIVATE_IMPORTS: &[(&str, &str)] = &[
    (
        "fuzz/src/derive.rs",
        "crates/weekend-db-macros/src/model.rs",
    ),
    (
        "fuzz/src/derive.rs",
        "crates/weekend-db-macros/src/record.rs",
    ),
    (
        "fuzz/src/derive.rs",
        "crates/weekend-db-macros/src/resolution.rs",
    ),
    ("fuzz/src/namespace.rs", REPLACEMENT),
    ("fuzz/src/values.rs", "tests/support/mod.rs"),
];
const COORD: &str = "apps/write-coordinator/src/native/";
const PEER_PROTOCOL: &str = "apps/study-peer/src/native/protocol.rs";

// Only modules included directly in the fuzz library can refer to a
// probe in that crate. Keep the linked engine and other packages intact.
fn fuzz_include(file: &str) -> bool {
    PRIVATE_IMPORTS
        .iter()
        .any(|&(_, included)| included == file)
        || file.starts_with(COORD)
        || matches!(file, PEER_PROTOCOL | "examples/support/study.rs")
}

// Importers need staging even when only their imported module has probes.
fn private_importer(file: &str) -> bool {
    PRIVATE_IMPORTS.iter().any(|(parent, _)| *parent == file)
}

// Only the direct import can refer to the probes. The engine and proc
// macro dependencies compile the original files in the same Cargo run.
fn stage(root: &Path, target: &str, file: &str, mut output: String) {
    // Keep Cargo's real build script intact. Compile only the instrumented
    // copy as an integration test, even when the same package is built later.
    if target == BUILD_DRIVER {
        assert_eq!(file, "tools/resource-envelope/build.rs");
        let path = root.join(DRIVER_TEST);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        use std::io::Write;
        fs::File::create_new(path)
            .unwrap()
            .write_all(output.as_bytes())
            .unwrap();
        return;
    }
    if target == FUZZ {
        for &(parent, module) in PRIVATE_IMPORTS {
            let name = module.rsplit('/').next().unwrap();
            let shadow = root.join(format!("fuzz/src/__r1_{name}"));
            if file == module {
                fs::write(shadow, output).unwrap();
                return;
            }
            if file == parent {
                let from = format!(r#"#[path = "../../{module}"]"#);
                assert_eq!(output.matches(&from).count(), 1, "{file}");
                output = output.replace(&from, &format!(r#"#[path = "__r1_{name}"]"#));
                // Either side of the import can be staged first.
                if !shadow.exists() {
                    fs::copy(root.join(module), shadow).unwrap();
                }
            }
        }
    }
    fs::write(root.join(file), output).unwrap();
}

fn instrument(root: &Path, inventory: &Value, target: &str) -> Vec<(String, String)> {
    let mut originals = vec![];
    let mut changes = BTreeMap::<&str, Edits>::new();
    for (id, d) in inventory["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        if d["target"] != target {
            continue;
        }
        let file = d["location"]["file"].as_str().unwrap();
        // Cross-package includes can also compile in an uninstrumented dependency.
        if target == FUZZ && !file.starts_with("fuzz/src/") && !fuzz_include(file) {
            continue;
        }
        if target == "weekend-replicate::live_month"
            && !file.starts_with("apps/weekend-replicate/examples/")
        {
            continue;
        }
        changes.entry(file).or_default().add(id, d);
    }
    for (file, mut edits) in changes {
        let src = fs::read_to_string(root.join(file)).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(&src)),
            inventory["files"][file],
            "{file}"
        );
        let instrumented = fixture_source(file, &src, inventory);
        edits.visit_file(&syn::parse_file(&instrumented).unwrap());
        let output = edits.emit(&instrumented);
        originals.push((file.to_owned(), src));
        stage(root, target, file, output);
    }
    let entry = inventory["targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["target"] == target)
        .unwrap()["entry"]
        .as_str()
        .unwrap();
    let destination = if target == BUILD_DRIVER {
        DRIVER_TEST
    } else {
        entry
    };
    let mut text = fs::read_to_string(root.join(destination)).unwrap();
    text.push_str("\n#[allow(dead_code)] mod __r1 {\n");
    text.push_str(&format!(
        "const COUNT: usize = {};\n",
        inventory["decisions"].as_array().unwrap().len()
    ));
    text.push_str(include_str!("trace/probes.rs"));
    text.push_str("\n}\n");
    assert!(originals.iter().any(|(path, _)| path == entry));
    fs::write(root.join(destination), text).unwrap();
    originals
}

// The serialization experiment's optional counters require a separate
// patched engine. Exercise its ordinary consumer against this checkout.
fn features(manifest: &str, args: &[&str]) -> Option<&'static str> {
    // Native drills and the base envelope check their feature-free engine
    // before doing any I/O. Only the compound driver needs fault injection.
    (manifest != "tools/serialization-scale/Cargo.toml"
        && !args.contains(&"weekend-resource-envelope")
        && !args.contains(&"native_faults")
        && !args.contains(&"native_quota"))
    .then_some("--all-features")
}

#[test]
fn envelope_launch_uses_the_unmodified_feature_guard() {
    let manifest = "tools/resource-envelope/Cargo.toml";
    assert_eq!(
        features(manifest, &["--bin", "weekend-resource-envelope"]),
        None
    );
    assert_eq!(
        features(manifest, &["--bin", "weekend-compound-resource"]),
        Some("--all-features")
    );
}

const TARGETS: &[(&str, &str, &[&str])] = &[
    (
        BUILD_DRIVER,
        "tools/resource-envelope/Cargo.toml",
        &["--test", "archived_engine"],
    ),
    #[cfg(unix)]
    (
        "weekend-db::native_quota",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "native_quota"],
    ),
    #[cfg(unix)]
    (
        "weekend-db::native_faults",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "native_faults"],
    ),
    (
        "weekend-atomic-model::weekend-atomic-model",
        "tools/atomic-model/Cargo.toml",
        &["--bin", "weekend-atomic-model"],
    ),
    (
        "weekend-atomic-model::budget",
        "tools/atomic-model/Cargo.toml",
        &["--bin", "budget"],
    ),
    (
        "weekend-probe::weekend_probe",
        "probe/rust/Cargo.toml",
        &["--lib"],
    ),
    (
        "typed-renamed-consumer::typed-renamed-consumer",
        "crates/weekend-db-typed/tests/renamed/Cargo.toml",
        &["--bin", "typed-renamed-consumer"],
    ),
    (
        "incident-recovery-consumer::incident-recovery-consumer",
        "tools/incident-recovery/Cargo.toml",
        &["--bin", "incident-recovery-consumer"],
    ),
    (
        "replica-progress-fixture::replica-progress-fixture",
        "tools/replica-progress-fixture/Cargo.toml",
        &["--bin", "replica-progress-fixture"],
    ),
    (
        "weekend-sqlite-baseline::weekend-sqlite-baseline",
        "tools/sqlite-baseline/Cargo.toml",
        &["--bin", "weekend-sqlite-baseline"],
    ),
    (
        "weekend-replicate::live_month",
        "Cargo.toml",
        &["-p", "weekend-replicate", "--example", "live_month"],
    ),
    (
        "weekend-db::recovery_scale",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "recovery_scale"],
    ),
    (
        "private-rust-consumer::private-rust-consumer",
        "examples/rust_package/Cargo.toml",
        &["--bin", "private-rust-consumer"],
    ),
    (
        "monthly-workload::monthly-workload",
        "tools/monthly-workload/Cargo.toml",
        &["--bin", "monthly-workload"],
    ),
    (
        "weekend-serialization-scale::cache-forks",
        "tools/serialization-scale/Cargo.toml",
        &["--example", "cache-forks"],
    ),
    (
        "weekend-native-soak::weekend-native-soak",
        "tools/soak/Cargo.toml",
        &["--bin", "weekend-native-soak"],
    ),
    (
        "weekend-serialization-scale::weekend-serialization-scale",
        "tools/serialization-scale/Cargo.toml",
        &["--bin", "weekend-serialization-scale"],
    ),
    // Run named fixtures in addition to the original CLI examples below.
    (
        "weekend-db::storage_lifecycle",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "storage_lifecycle"],
    ),
    (
        "weekend-db::typed",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "typed"],
    ),
    (
        "weekend-db::study_progress",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "study_progress"],
    ),
    (
        "weekend-db::crdt_policy_migration",
        "Cargo.toml",
        &["-p", "weekend-db", "--example", "crdt_policy_migration"],
    ),
    (
        "xtask::xtask",
        "Cargo.toml",
        &["-p", "xtask", "--bin", "xtask"],
    ),
    (
        "weekend-decision-inventory::weekend-decision-inventory",
        "tools/decision-inventory/Cargo.toml",
        &["--bin", "weekend-decision-inventory"],
    ),
    (
        "weekend-db-fuzz::weekend_db_fuzz",
        "fuzz/Cargo.toml",
        &["--lib"],
    ),
    (
        "weekend-sqlite-baseline::sqlite-comparator",
        "tools/sqlite-baseline/Cargo.toml",
        &["--bin", "sqlite-comparator"],
    ),
    (
        "weekend-resource-envelope::weekend-compound-resource",
        "tools/resource-envelope/Cargo.toml",
        &["--bin", "weekend-compound-resource"],
    ),
    (
        "weekend-resource-envelope::weekend-resource-envelope",
        "tools/resource-envelope/Cargo.toml",
        &["--bin", "weekend-resource-envelope"],
    ),
];

#[test]
#[ignore = "builds separate instrumented test binaries"]
fn observe_tooling() {
    observe(None, &[]);
}

fn observation_directory(target: Option<&str>) -> &'static str {
    match target {
        None => "observed",
        Some(name) => {
            assert!(TARGETS.iter().any(|t| t.0 == name), "unknown target {name}");
            "observed-preview"
        }
    }
}

#[test]
fn preview_observations_are_separate_and_require_exact_targets() {
    assert_eq!(observation_directory(None), "observed");
    assert_eq!(observation_directory(Some(FUZZ)), "observed-preview");
    for bad in ["", "xtask", "../observed", "all"] {
        assert!(std::panic::catch_unwind(|| observation_directory(Some(bad))).is_err());
    }
}

// A development run can consume one fresh target directly in memory. It
// never writes a report or invalidates the full campaign's observations.
fn observe(only: Option<&str>, inputs: &[&str]) -> Value {
    observe_with(only, inputs, None)
}

type SelectTests<'a> = &'a mut dyn FnMut(&str) -> Vec<String>;

fn observe_with(only: Option<&str>, inputs: &[&str], mut select: Option<SelectTests<'_>>) -> Value {
    assert!(only.is_some() || (inputs.is_empty() && select.is_none()));
    assert!(inputs.is_empty() || select.is_none());
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .unwrap();
    let base = root.join("target/r1/review");
    let inventory: Value =
        serde_json::from_slice(&fs::read(base.join("inventory.json")).unwrap()).unwrap();
    let scratch = root
        .join("target/r1")
        .join(observation_directory(only))
        .join(if cfg!(debug_assertions) {
            "debug"
        } else {
            "release"
        });
    fs::create_dir_all(&scratch).unwrap();
    let copy = scratch.join("checkout");
    fs::create_dir(&copy)
        .expect("use a fresh checkout directory, preserve any interrupted trace before retrying");
    let previous = scratch.join("observations.json");
    if only.is_none() && previous.try_exists().unwrap() {
        fs::remove_file(&previous).unwrap();
    }
    copy_replay_sources(&root, &copy);
    let events = copy.join("events");
    assert!(!events.exists());
    for (file, expected) in inventory["files"].as_object().unwrap() {
        let bytes = fs::read(copy.join(file)).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(bytes)), *expected, "{file}");
    }
    let mut suites = BTreeMap::new();
    let command = |manifest: &str, action: &str, args: &[&str]| {
        let mut cmd = Command::new("cargo");
        cmd.current_dir(&copy)
            .env("R1_EVENTS", &events)
            .env("CARGO_TARGET_DIR", scratch.join("build"))
            .arg(action)
            .args(features(manifest, args))
            .args(["--offline", "--locked", "--manifest-path", manifest]);
        if !cfg!(debug_assertions) {
            cmd.arg("--release");
        }
        cmd
    };

    for &(target, manifest, args) in TARGETS {
        if only.is_some_and(|name| name != target) {
            continue;
        }
        let originals = instrument(&copy, &inventory, target);
        let selected;
        let refs;
        let inputs = if let Some(choose) = select.take() {
            let list = command(manifest, "test", args)
                .args(args)
                .args(["--", "--list"])
                .stderr(std::process::Stdio::inherit())
                .output()
                .unwrap();
            assert!(list.status.success(), "could not list {target}");
            selected = choose(&String::from_utf8(list.stdout).unwrap());
            refs = selected.iter().map(String::as_str).collect::<Vec<_>>();
            refs.as_slice()
        } else {
            inputs
        };
        // Image construction tests need a fresh OnceLock each, independent of which
        // history or recovery test the parallel harness schedules first.
        let mut cmd = command(manifest, "test", args);
        cmd.args(args).args(["--", "--test-threads=3"]);
        let isolated: &[&str] = match target {
            _ if !inputs.is_empty() => inputs,
            FUZZ => &[
                "namespace::replay_namespace",
                "tests_local::packed_images_distinguish_capacity_and_history",
            ],
            // A concurrent fork can temporarily inherit this fixture's
            // writer until exec, preventing the final read from seeing EOF.
            "xtask::xtask" => {
                &["supervise::unix::tests_local::drain_tracks_partial_buffers_cap_and_eof"]
            }
            _ => &[],
        };
        for &witness in isolated {
            let run = command(manifest, "test", args)
                .args(args)
                .args(["--", "--exact", witness])
                .stderr(std::process::Stdio::inherit())
                .output()
                .unwrap();
            let text = String::from_utf8(run.stdout).unwrap();
            assert!(
                run.status.success()
                    && text.contains(&format!("test {witness} ... ok"))
                    && text.contains("test result: ok. 1 passed; 0 failed;"),
                "{text}"
            );
            cmd.args(["--skip", witness]);
        }
        if !inputs.is_empty() {
            // An exact input preview is a subset even if its caller
            // accidentally lists all tests. Never run or report it as a suite.
            println!("{target} {} exact preview inputs passed", inputs.len());
            suites.insert(target.to_owned(), inputs.len());
            for (path, src) in originals {
                fs::write(copy.join(path), src).unwrap();
            }
            continue;
        }
        // This one reads the actual source and checks the exact mutation
        // selectors. It must run in the unmodified workspace suite.
        if target == "xtask::xtask" {
            cmd.args([
                "--skip",
                "mutations::tests::every_frozen_expression_still_matches_current_production_source",
            ]);
        }
        let output = cmd.stderr(std::process::Stdio::inherit()).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(output.status.success(), "{target}: {stdout}");
        let passed = stdout
            .lines()
            .filter(|l| l.starts_with("test ") && l.ends_with(" ... ok"))
            .count();
        assert!(
            passed > 0 && stdout.contains(&format!("test result: ok. {passed} passed; 0 failed;")),
            "{target}: {stdout}"
        );
        let passed = passed + isolated.len();
        println!("{target} {passed} passed");
        suites.insert(target.to_owned(), passed);
        for (path, src) in originals {
            fs::write(copy.join(path), src).unwrap();
        }
    }
    for &(name, marker) in EXAMPLES.iter().filter(|_| only.is_none()) {
        let target = format!("weekend-db::{name}");
        let originals = instrument(&copy, &inventory, &target);
        let runs = example(&copy, name, marker, || command("Cargo.toml", "run", &[]));
        println!("{target} {runs} passed");
        *suites.entry(target).or_default() += runs;
        for (path, src) in originals {
            fs::write(copy.join(path), src).unwrap();
        }
    }
    let raw = fs::read_to_string(&events).unwrap();
    let mut rows = BTreeMap::new();
    let mut witnesses = BTreeMap::new();
    for line in raw.lines() {
        let mut fields = line.splitn(3, '\t');
        let id: usize = fields.next().unwrap().parse().unwrap();
        let code: u32 = fields.next().unwrap().parse().unwrap();
        let test = fields.next().unwrap().trim_matches('"');
        let d = &inventory["decisions"][id];
        assert!(suites.contains_key(d["target"].as_str().unwrap()));
        witnesses
            .entry(d["id"].as_str().unwrap())
            .or_insert_with(BTreeMap::new)
            .entry(code)
            .or_insert_with(std::collections::BTreeSet::new)
            .insert(test);
        rows.entry(d["id"].as_str().unwrap())
            .or_insert_with(BTreeMap::new)
            .entry(code)
            .or_insert(test);
    }
    for target in suites.keys() {
        assert!(
            rows.keys().any(|id| id.starts_with(&format!("{target}:"))),
            "no observations for {target}"
        );
    }
    let report = serde_json::json!({
        "host": scope::host(),
        "source": inventory["source_set_sha256"],
        "probe":fingerprint(),
        "profile": if cfg!(debug_assertions){"debug"}else{"release"},
        "suites":suites,
        "rows":rows,"witnesses":witnesses,
    });
    if only.is_none() {
        fs::write(copy.join("complete"), serde_json::to_vec(&report).unwrap()).unwrap();
        fs::rename(copy.join("complete"), previous).unwrap();
    } else {
        assert_eq!(suites.len(), 1);
    }
    fs::remove_dir_all(copy).unwrap();
    report
}

#[path = "trace/check.rs"]
mod check;
#[path = "trace/scope.rs"]
mod scope;

#[test]
fn constant_and_child_setup_code_are_left_untouched() {
    let code = "const fn f(){one()} fn g(){command.pre_exec(||two()); three()}";
    let mut edits = Edits::default();
    for name in ["one", "two", "three"] {
        let offset = code.find(name).unwrap();
        edits.surround(offset..offset + name.len() + 2, "logged(".into(), ")");
    }
    edits.visit_file(&syn::parse_file(code).unwrap());
    assert_eq!(edits.emit(code), code.replace("three()", "logged(three())"));
}

#[test]
fn probes_wrap_nested_expressions_without_reordering_or_repeating_them() {
    let mut edits = Edits::default();
    edits.surround(0..3, "leaf(".into(), ")");
    edits.surround(0..9, "both(".into(), ")");
    edits.surround(0..3, "inner(".into(), ")");
    edits.surround(6..9, "leaf(".into(), ")");
    assert_eq!(
        edits.emit("a()|| b()"),
        "both(leaf(inner(a()))|| leaf(b()))"
    );
}

#[path = "trace/operations.rs"]
mod operations;
fn copy_replay_sources(root: &Path, copy: &Path) {
    copy_sources(root, copy);
    // Cargo can continue searching past the copied workspace's exclusion
    // and find the outer checkout. Keep the standalone probe standalone.
    let manifest = copy.join("probe/rust/Cargo.toml");
    let text = fs::read_to_string(&manifest).unwrap();
    assert!(!text.contains("[workspace]"));
    fs::write(manifest, format!("{text}\n[workspace]\n")).unwrap();
}
fn copy_sources(root: &Path, copy: &Path) {
    let files = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "-z"])
        .output()
        .unwrap();
    assert!(files.status.success());
    for file in std::str::from_utf8(&files.stdout)
        .unwrap()
        .split_terminator('\0')
    {
        let path = copy.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::copy(root.join(file), path).unwrap();
    }
}
const EXAMPLES: &[(&str, &str)] = &[
    ("memory", "Historical Alice, current Alicia"),
    ("file", "Reopened current Alicia and retained Alice"),
    ("raw_tasks", "Restored done=false from checkpoint"),
    ("simulated", "ambiguous publication resolved by recovery"),
    ("typed", "preserved nickname"),
    ("study_progress", "Later reviewed edit"),
    ("crdt_policy_migration", "repeat sync adds no commits"),
    ("storage_lifecycle", "verified_compact_after_release32,"),
];
fn example(copy: &Path, name: &str, marker: &str, command: impl Fn() -> Command) -> usize {
    let disk = matches!(name, "file" | "typed" | "storage_lifecycle");
    let runs = if name == "typed" { 2 } else { 1 };
    for pass in 0..runs {
        let mut cmd = command();
        cmd.args(["--example", name]);
        if disk && pass == 0 {
            cmd.arg("--").arg(copy.join(format!("fixture-{name}")));
        }
        let output = cmd.stderr(std::process::Stdio::inherit()).output().unwrap();
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success() && stdout.contains(marker),
            "{name}: {stdout}"
        );
    }
    runs
}

#[cfg(unix)]
#[path = "trace/tier_a.rs"]
mod tier_a;

#[path = "trace/obligations.rs"]
mod obligations;

#[test]
fn while_binding_observes_one_pull_and_never_infers_exit_from_break() {
    for (pat, expected) in [
        ("Some(parent)", 2),
        ("Some(v)", 2),
        ("Some(key)", 2),
        ("Some(1)", 0),
        ("Some(parent @ 1)", 0),
    ] {
        let src = format!("fn f(){{ while let {pat} = stack.pop() {{ break; }} }}");
        let mut e = Edits::default();
        for (i, (kind, token)) in [("while", "while"), ("pattern_test", "let")]
            .into_iter()
            .enumerate()
        {
            e.sites.insert((kind.into(), src.find(token).unwrap()), i);
        }
        e.visit_file(&syn::parse_file(&src).unwrap());
        let out = e.emit(&src);
        syn::parse_file(&out).unwrap();
        assert_eq!(out.matches("stack.pop()").count(), 1);
        assert_eq!(out.matches("__r1::residual").count(), expected);
        assert!(out.ends_with("{ break; } }"));
    }
}

#[test]
fn guarded_binding_preserves_short_circuits_and_waits_for_branch_entry() {
    for otherwise in ["", " else { miss() }"] {
        let src = format!(
            "fn f(){{ if let Some(i) = first()? && (valid(i)? || fallback(i)) {{ use_it(i) }}{otherwise} }}"
        );
        let at = |part: &str| src.find(part).unwrap();
        let mut e = Edits::default();
        e.sites.insert(("if".into(), at("if")), 1);
        e.sites.insert(("pattern_test".into(), at("let Some")), 2);
        e.binary.insert((at("let Some"), at(" { use_it")), 3);
        e.visit_file(&syn::parse_file(&src).unwrap());
        let out = e.emit(&src);
        syn::parse_file(&out).unwrap();
        for call in ["first()?", "valid(i)?", "fallback(i)", "use_it(i)"] {
            assert_eq!(out.matches(call).count(), 1);
        }
        let prefix = &out[..out.find("fallback(i)").unwrap()];
        assert!(!prefix.contains("__r1::hit") && !prefix.contains("__r1::verdict"));
        assert!(out.contains(
            "atom(&__r1_guard_1,1,valid(i)?) || crate::__r1::atom(&__r1_guard_1,2,fallback(i))"
        ));
        for marker in ["verdict(1,", "hit(2,", "verdict(3,"] {
            assert_eq!(out.matches(marker).count(), 2, "{out}");
        }
    }
}

#[test]
fn let_chains_preserve_binding_scope_and_only_count_completed_branches() {
    let src = "fn f(){ if let Some(i) = first()? && valid(i) && let Ok(x) = last(i) { use_it(x) } else if other() { stop() } }";
    let mut e = Edits::default();
    let at = |s: &str| src.find(s).unwrap();
    e.sites.insert(("if".into(), at("if")), 1);
    e.sites.insert(("pattern_test".into(), at("let Some")), 2);
    e.sites.insert(("pattern_test".into(), at("let Ok")), 3);
    e.binary.insert((at("let Some"), at(" && let Ok")), 4);
    e.binary.insert((at("let Some"), at(" { use_it")), 5);
    e.visit_file(&syn::parse_file(src).unwrap());
    let out = e.emit(src);
    syn::parse_file(&out).unwrap();
    for call in ["first()?", "valid(i)", "last(i)", "other()", "use_it(x)"] {
        assert_eq!(out.matches(call).count(), 1);
    }
    assert!(!out[..out.find("last(i)").unwrap()].contains("__r1::hit"));
    for marker in [
        "chain(1,3,",
        "chain(4,2,",
        "chain(5,3,",
        "pattern(2,0,",
        "pattern(3,2,",
    ] {
        assert_eq!(out.matches(marker).count(), 2, "{out}");
    }
}

// Replace only macro paths. Preserve all operand offsets, formatting
// arguments, strings and comments, and exclude appended test modules.
fn count_checks(source: &str) -> String {
    struct Paths(Vec<(Range<usize>, &'static str)>);
    impl<'a> Visit<'a> for Paths {
        fn visit_macro(&mut self, m: &'a syn::Macro) {
            let name = if m.path.is_ident("assert_eq") {
                "v::eq    "
            } else if m.path.is_ident("assert") {
                "v::ok "
            } else {
                return;
            };
            self.0.push((m.path.span().byte_range(), name));
        }
        fn visit_item_mod(&mut self, _: &'a syn::ItemMod) {}
    }
    let mut paths = Paths(vec![]);
    paths.visit_file(&syn::parse_file(source).unwrap());
    assert!(!paths.0.is_empty());
    let mut output = source.to_owned();
    for (at, name) in paths.0 {
        assert_eq!(at.len(), name.len());
        output.replace_range(at, name);
    }
    output.push('\n');
    output.push_str(include_str!("trace/checked.rs"));
    output
}

#[test]
fn comparison_counts_keep_source_offsets_and_leave_nested_modules_alone() {
    let src =
        r#"fn f(){assert!(a());assert_eq!(b(),1); if ok(){}} mod other{fn g(){assert!(true)}} "#;
    let copy = count_checks(src);
    assert_eq!(copy.find("if ok"), src.find("if ok"));
    assert_eq!(copy.matches("a()").count(), 1);
    assert_eq!(copy.matches("b()").count(), 1);
    assert!(copy.contains("fn g(){assert!(true)}"));
    syn::parse_file(&copy).unwrap();
}

#[test]
fn model_recorders_preserve_offsets_and_require_exact_call_sites() {
    for (file, src, calls) in [
        (
            "fuzz/src/history.rs",
            include_str!("../../../fuzz/src/history.rs"),
            &["target.arm(step, fault)", ".crash(if power"][..],
        ),
        (
            "fuzz/src/operations.rs",
            include_str!("../../../fuzz/src/operations.rs"),
            &["destination.arm(", ".crash(if power"][..],
        ),
        (
            "fuzz/src/registers.rs",
            include_str!("../../../fuzz/src/registers.rs"),
            &["reopen(&mut databases"][..],
        ),
        (
            "fuzz/src/peer.rs",
            include_str!("../../../fuzz/src/peer.rs"),
            &["protocol::command("][..],
        ),
        (
            "fuzz/src/coordinator.rs",
            include_str!("../../../fuzz/src/coordinator.rs"),
            &[
                "protocol::handle(&mut db, command)",
                "sequenced::handle(&mut db, &command)",
                "sequenced::admit(&db)",
            ][..],
        ),
        (
            "fuzz/src/derive.rs",
            include_str!("../../../fuzz/src/derive.rs"),
            &["syn::parse2::<syn::File>(output)"][..],
        ),
    ] {
        let copy = offline_inputs(file, src);
        syn::parse_file(&copy).unwrap();
        assert_eq!(src.len(), copy.len());
        assert!(src.match_indices('?').eq(copy.match_indices('?')));
        for call in calls {
            assert!(!copy.contains(call));
            let stale = src.replacen(call, "changed", 1);
            assert!(std::panic::catch_unwind(|| offline_inputs(file, &stale)).is_err());
        }
    }
}

#[test]
fn lifecycle_test_dispatch_preserves_the_verifier_and_native_call_sites() {
    let file = "examples/storage_lifecycle.rs";
    let src = include_str!("../../../examples/storage_lifecycle.rs");
    let copy = offline_inputs(file, src);
    let before = src.find("let directory =").unwrap();
    let after = src.find("fs::create_dir").unwrap();
    assert_eq!(src[..before], copy[..before]);
    assert_eq!(src[after..], copy[after..]);
    assert!(copy.contains("#[cfg(test)] return tests_local::run(verify);"));
    let stale = src.replacen("provide a new output directory", "stale", 1);
    assert!(std::panic::catch_unwind(|| offline_inputs(file, &stale)).is_err());
}

#[test]
fn direct_imports_leave_the_linked_source_intact_in_either_order() {
    let root = std::env::temp_dir().join(format!("weekend-direct-import-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    struct Scratch(std::path::PathBuf);
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _scratch = Scratch(root.clone());
    let names = PRIVATE_IMPORTS
        .iter()
        .map(|(_, p)| p.rsplit('/').next().unwrap())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(names.len(), PRIVATE_IMPORTS.len());
    for before in [true, false] {
        let copy = root.join(before.to_string());
        fs::create_dir_all(copy.join("fuzz/src")).unwrap();
        for &(_, module) in PRIVATE_IMPORTS {
            fs::create_dir_all(copy.join(module).parent().unwrap()).unwrap();
            fs::write(copy.join(module), "original").unwrap();
        }
        for &(parent, module) in PRIVATE_IMPORTS {
            let import = fs::read_to_string(
                Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../..")
                    .join(parent),
            )
            .unwrap();
            if before {
                stage(&copy, FUZZ, module, "probe".into());
            }
            stage(&copy, FUZZ, parent, import);
            if !before {
                stage(&copy, FUZZ, module, "probe".into());
            }
            let name = module.rsplit('/').next().unwrap();
            let private = format!("__r1_{name}");
            assert!(
                fs::read_to_string(copy.join(parent))
                    .unwrap()
                    .contains(&private)
            );
            assert_eq!(
                fs::read_to_string(copy.join("fuzz/src").join(private)).unwrap(),
                "probe"
            );
            assert_eq!(fs::read_to_string(copy.join(module)).unwrap(), "original");
        }
    }
}
