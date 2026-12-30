//! Controlled propagation checks at the return boundary of the containing
//! function. A closure, async block or try block can change that boundary.
use super::*;
use syn::{spanned::Spanned, visit};

pub(super) const LEDGER: &str = "docs/decisions/tooling-propagation.md";
const ABI_LOOKUP_TEST: &str =
    "abi::tests_artifacts::smoke_distinguishes_unsupported_storage_from_a_nonreplaceable_file";

#[test]
#[ignore = "explore fallible checks using the corresponding source observation"]
fn campaign() {
    exercise_campaign(false, LEDGER)
}

#[test]
#[ignore = "replay the exact test named for each reviewed propagation check"]
fn replay_reviewed() {
    exercise_campaign(true, LEDGER)
}

#[derive(Clone, Copy, PartialEq)]
enum Controller {
    NativeUpgrade,
    Readiness,
    Joined,
    Shipment,
}

enum Boundary {
    Return,
    Callback,
    Controller,
}

#[derive(Default)]
struct Instrument {
    sites: BTreeMap<usize, usize>,
    edits: Edits,
    bound: BTreeSet<usize>,
    tests: BTreeSet<String>,
    infer_callbacks: bool,
    calendar: bool,
    inline_reader: bool,
    delivery: bool,
    visitor: bool,
    // Only in the adapted controller files with offline fixture witnesses.
    scripted: Option<&'static str>,
    controller: Option<(&'static str, Controller)>,
    active: Option<Controller>,
    result_tail: Option<usize>,
}

impl Instrument {
    // Keep unsafe functions outside the normal visitor. This one private Rust
    // method returns from a real lookup before the fixture calls the export.
    // Inject only into its Result, never into the symbol or an extern frame.
    fn abi_lookup(&mut self, target: &str, file: &str, syntax: &syn::File) {
        if target != "xtask::xtask"
            || file != "xtask/src/abi.rs"
            || !self
                .tests
                .contains(ABI_LOOKUP_TEST.rsplit("::").next().unwrap())
        {
            return;
        }
        let expected = quote::quote! {
            unsafe fn symbol<T: Copy>(&self, name: &[u8]) -> Result<T> {
                Ok(*unsafe { self.library.get::<T>(name) }?)
            }
        };
        for item in &syntax.items {
            if let syn::Item::Impl(api) = item
                && api.trait_.is_none()
                && api.unsafety.is_none()
                && api.generics.params.is_empty()
                && matches!(&*api.self_ty, syn::Type::Path(t) if t.path.is_ident("Api"))
            {
                for member in &api.items {
                    if let syn::ImplItem::Fn(method) = member
                        && method.sig.ident == "symbol"
                        && quote::quote!(#method).to_string() == expected.to_string()
                    {
                        self.instrument_frame(&method.block, Boundary::Return);
                    }
                }
            }
        }
    }

    fn body(&mut self, sig: &syn::Signature, block: &syn::Block) {
        if sig.constness.is_some()
            || sig.asyncness.is_some()
            || sig.unsafety.is_some()
            || sig.abi.is_some()
        {
            return;
        }
        if result_type(&sig.output) {
            let outer = self.active;
            self.active = self
                .controller
                .and_then(|(owner, kind)| (sig.ident == owner).then_some(kind));
            if self.active.is_some() {
                self.instrument_frame(block, Boundary::Controller);
            } else {
                self.instrument_frame(block, Boundary::Return);
            }
            self.active = outer;
        } else if (self.calendar && (sig.ident == "main" || sig.ident == "verify"))
            || (self.inline_reader && sig.ident == "drain")
            || (self.scripted == Some("read") && sig.ident == "schema_index_migration")
        {
            self.visit_block(block);
        }
    }

    fn instrument_frame(&mut self, block: &syn::Block, boundary: Boundary) {
        let count = self.bound.len();
        // A direct tail expression inherits this frame's Result type.
        // Do not infer the type of other collect() calls in the same body.
        let outer = self.result_tail;
        self.result_tail = match block.stmts.last() {
            Some(syn::Stmt::Expr(syn::Expr::MethodCall(call), None)) => {
                Some(call.method.span().byte_range().start)
            }
            _ => None,
        };
        self.visit_block(block);
        self.result_tail = outer;
        if self.bound.len() != count {
            self.wrap_frame(block, boundary);
        }
    }
    fn wrap_frame(&mut self, block: &syn::Block, boundary: Boundary) {
        // A synchronous callback can return while its controller still
        // owns a worker or transport. Keep the callback's own verdict but
        // don't unwind until the controller has returned and dropped locals.
        if matches!(boundary, Boundary::Controller) {
            self.edits.surround(
                block.span().byte_range(),
                "{let __wdb_pending=crate::__flow::Pending::default();__wdb_pending.retired("
                    .into(),
                ")}",
            );
        }
        if self.visitor {
            assert!(matches!(boundary, Boundary::Return));
            self.edits.surround(
                block.span().byte_range(),
                "{let __wdb_frame=crate::__flow::Frame::default();__wdb_frame.finish(crate::__flow::Visitor((||".into(),
                ")())).0}",
            );
        } else {
            self.edits.surround(
                block.span().byte_range(),
                if matches!(boundary, Boundary::Callback) {
                    "{let __wdb_frame=crate::__flow::Frame::default();__wdb_frame.callback(&__wdb_pending,(||".into()
                } else {
                    "{let __wdb_frame=crate::__flow::Frame::default();__wdb_frame.finish((||".into()
                },
                ")())}",
            );
        }
    }

    fn callbacks<'a>(&mut self, call: impl Spanned, args: impl Iterator<Item = &'a syn::Expr>) {
        let before = self.bound.len();
        for arg in args {
            if let syn::Expr::Closure(c) = arg {
                if c.asyncness.is_none()
                    && let syn::Expr::Block(body) = c.body.as_ref()
                {
                    self.instrument_frame(&body.block, Boundary::Callback);
                } else if c.asyncness.is_none()
                    && match c.body.as_ref() {
                        syn::Expr::Match(_) => self.scripted == Some("cleanup_with"),
                        syn::Expr::Call(call) if self.calendar => matches!(call.func.as_ref(),
                            syn::Expr::Path(p) if p.path.is_ident("Ok")),
                        _ => false,
                    }
                {
                    // Quota cleanup and the calendar reader also have
                    // expression bodies. Keep their original return types.
                    let count = self.bound.len();
                    self.visit_expr(&c.body);
                    if self.bound.len() != count {
                        self.edits.surround(
                            c.body.span().byte_range(),
                            "{let __wdb_frame=crate::__flow::Frame::default();__wdb_frame.callback(&__wdb_pending,(||{".into(),
                            "})())}",
                        );
                    }
                }
            } else {
                self.visit_expr(arg)
            }
        }
        if before != self.bound.len() {
            self.edits.surround(
                call.span().byte_range(),
                "{let __wdb_pending=crate::__flow::Pending::default();__wdb_pending.retired("
                    .into(),
                ")}",
            );
        }
    }
    fn closure(&mut self, c: &syn::ExprClosure, known_result: bool) {
        if c.asyncness.is_none()
            && (known_result || result_type(&c.output))
            && let syn::Expr::Block(body) = c.body.as_ref()
        {
            self.instrument_frame(&body.block, Boundary::Return);
        }
    }

    // Only inspect the caller thread. In particular, never walk a spawn
    // argument or turn a supervisor's return into a client verdict.
    fn scoped_callback(&mut self, block: &syn::Block) {
        for stmt in &block.stmts {
            match (self.active, stmt) {
                (Some(Controller::Joined), syn::Stmt::Expr(syn::Expr::Try(outer), _))
                    if let syn::Expr::Try(inner) = outer.expr.as_ref()
                        && let syn::Expr::MethodCall(map) = inner.expr.as_ref()
                        && map.method == "map_err"
                        && matches!(map.receiver.as_ref(), syn::Expr::MethodCall(join) if join.method == "join") =>
                {
                    // Both ? operators run after join. Keep the mapped
                    // join error distinct from the worker's own Result.
                    let before = self.bound.len();
                    self.instrument_try(outer);
                    self.instrument_try(inner);
                    if self.bound.len() != before {
                        self.wrap_frame(block, Boundary::Callback);
                    }
                    return;
                }
                (Some(Controller::Readiness), syn::Stmt::Local(local))
                    if matches!(&local.pat, syn::Pat::Ident(p) if p.ident == "outcome")
                        && let Some(init) = &local.init
                        && let syn::Expr::Call(call) = init.expr.as_ref()
                        && let Some(c) = immediate_closure(call)
                        && let Some(body) = callback_body(c, "action") =>
                {
                    self.instrument_frame(body, Boundary::Callback);
                    return;
                }
                _ => {}
            }
        }
    }
}

fn immediate_closure(call: &syn::ExprCall) -> Option<&syn::ExprClosure> {
    if call.args.is_empty()
        && let syn::Expr::Paren(f) = call.func.as_ref()
        && let syn::Expr::Closure(c) = f.expr.as_ref()
        && c.inputs.is_empty()
    {
        Some(c)
    } else {
        None
    }
}

fn callback_body<'a>(c: &'a syn::ExprClosure, tail: &str) -> Option<&'a syn::Block> {
    if c.asyncness.is_none()
        && tail_call(c).is_some_and(|p| p.is_ident(tail))
        && let syn::Expr::Block(body) = c.body.as_ref()
    {
        Some(&body.block)
    } else {
        None
    }
}

fn tail_call(c: &syn::ExprClosure) -> Option<&syn::Path> {
    let syn::Expr::Block(b) = c.body.as_ref() else {
        return None;
    };
    let syn::Stmt::Expr(syn::Expr::Call(call), None) = b.block.stmts.last()? else {
        return None;
    };
    let syn::Expr::Path(p) = call.func.as_ref() else {
        return None;
    };
    Some(&p.path)
}

fn result_type(output: &syn::ReturnType) -> bool {
    matches!(output, syn::ReturnType::Type(_, ty)
        if matches!(ty.as_ref(), syn::Type::Path(p) if p.path.segments.last().is_some_and(|s| matches!(s.ident.to_string().as_str(), "Result" | "Observed" | "AppResult" | "DbResult"))))
}

impl<'a> Visit<'a> for Instrument {
    fn visit_field_value(&mut self, field: &'a syn::FieldValue) {
        if self.active == Some(Controller::Shipment)
            && matches!(&field.member, syn::Member::Named(name) if name == "before_first_reply")
            && let syn::Expr::Call(some) = &field.expr
            && matches!(some.func.as_ref(), syn::Expr::Path(p) if p.path.is_ident("Some"))
            && some.args.len() == 1
            && let syn::Expr::Closure(c) = &some.args[0]
            && c.inputs.is_empty()
            && let Some(body) = callback_body(c, "Ok")
        {
            self.instrument_frame(body, Boundary::Callback);
        } else {
            visit::visit_field_value(self, field)
        }
    }

    fn visit_local(&mut self, l: &'a syn::Local) {
        if self.active == Some(Controller::NativeUpgrade)
            && matches!(&l.pat, syn::Pat::Ident(p) if p.ident == "native")
            && let Some(init) = &l.init
            && let syn::Expr::Closure(c) = init.expr.as_ref()
            && let Some(body) = callback_body(c, "copy_tree")
        {
            self.instrument_frame(body, Boundary::Callback);
        } else {
            visit::visit_local(self, l)
        }
    }

    fn visit_item_fn(&mut self, f: &'a syn::ItemFn) {
        let attr = |name: &str| f.attrs.iter().any(|a| a.path().is_ident(name));
        if attr("test") {
            if self.tests.contains(&f.sig.ident.to_string())
                && !attr("ignore")
                && !attr("should_panic")
            {
                self.edits.surround(
                    f.block.span().byte_range(),
                    "{crate::__flow::fixture(||".into(),
                    ")}",
                );
            }
        } else {
            self.body(&f.sig, &f.block)
        }
    }
    fn visit_impl_item_fn(&mut self, f: &'a syn::ImplItemFn) {
        if self.delivery && f.sig.ident == "deserialize" {
            // Its nested Visitor methods own the ? sites. The outer
            // deserializer has a different, potentially borrowed error.
            self.visit_block(&f.block);
            return;
        }
        let prior = self.visitor;
        self.visitor = self.delivery
            && matches!(
                f.sig.ident.to_string().as_str(),
                "visit_map" | "visit_seq" | "visit_f64"
            );
        self.body(&f.sig, &f.block);
        self.visitor = prior;
    }
    fn visit_trait_item_fn(&mut self, f: &'a syn::TraitItemFn) {
        if let Some(block) = &f.default {
            self.body(&f.sig, block);
        }
    }
    fn visit_expr_call(&mut self, e: &'a syn::ExprCall) {
        if matches!(
            self.active,
            Some(Controller::Joined | Controller::Readiness)
        ) && let syn::Expr::Path(p) = e.func.as_ref()
            && p.path
                .segments
                .iter()
                .rev()
                .take(2)
                .map(|s| &s.ident)
                .eq(["scope", "thread"])
            && e.args.len() == 1
            && let syn::Expr::Closure(c) = &e.args[0]
            && c.asyncness.is_none()
            && let syn::Expr::Block(body) = c.body.as_ref()
        {
            self.scoped_callback(&body.block);
            return;
        }
        // The transcript reader runs the drain inline. Only descend to
        // its nested Result frame, never into a thread::spawn callback.
        if self.inline_reader
            && matches!(e.func.as_ref(),syn::Expr::Path(p) if p.path.segments.len()==2 && p.path.segments[0].ident=="reader" && p.path.segments[1].ident=="spawn")
            && e.args.len() == 1
            && let syn::Expr::Closure(c) = &e.args[0]
        {
            self.visit_expr(&c.body);
            return;
        }
        // Immediate closures finish before the caller starts cleanup.
        if let Some(c) = immediate_closure(e) {
            let result = tail_call(c).is_some_and(|p| {
                p.is_ident("Ok") || (self.scripted == Some("with_volume") && p.is_ident("test"))
            });
            self.closure(c, result);
        } else if let syn::Expr::Path(p) = e.func.as_ref()
            && match self.scripted {
                Some(name @ ("held_fixture" | "proc_stats" | "cleanup_with")) => {
                    p.path.is_ident(name)
                }
                Some("with_volume") => p.path.is_ident("retry_detach"),
                _ => false,
            }
        {
            self.callbacks(e, e.args.iter());
        } else {
            visit::visit_expr_call(self, e)
        }
    }
    fn visit_expr_closure(&mut self, c: &'a syn::ExprClosure) {
        // A return probe unwinds the callback. Never infer this boundary
        // for process startup, readiness or live maintenance callbacks.
        let result = tail_call(c).is_some_and(|p| {
            (self.infer_callbacks && p.is_ident("Ok"))
                || (self.scripted == Some("apfs_phase")
                    && p.segments.len() == 2
                    && p.segments[0].ident == "delivery"
                    && p.segments[1].ident == "read_json")
        });
        self.closure(c, result)
    }
    fn visit_expr_async(&mut self, _: &'a syn::ExprAsync) {}
    fn visit_expr_try_block(&mut self, _: &'a syn::ExprTryBlock) {}
    fn visit_expr_const(&mut self, _: &'a syn::ExprConst) {}
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        // These private adapters accept synchronous Result callbacks.
        // A failing callback exits at its own frame, never at the caller.
        // The existing block reader in verify already has its own Result
        // boundary. Only add the missing expression-bodied read here.
        let read = self.calendar
            && e.method == "read"
            && e.args.len() == 1
            && matches!(&e.args[0], syn::Expr::Closure(c) if matches!(c.body.as_ref(), syn::Expr::Call(_)));
        if self.scripted.is_some_and(|name| e.method == name)
            || (self.calendar && (e.method == "write" || e.method == "update"))
            || read
            || (self.scripted == Some("cleanup_with")
                && e.method == "map"
                && matches!(e.receiver.as_ref(), syn::Expr::MethodCall(call)
                    if call.method == "as_ref" && call.args.is_empty()
                    && matches!(call.receiver.as_ref(), syn::Expr::Path(p) if p.path.is_ident("scratch"))))
        {
            self.visit_expr(&e.receiver);
            self.callbacks(e, e.args.iter());
            return;
        }
        // A map directly collected into Result has its own return
        // boundary. Do not attribute a failed element to the caller.
        if e.method == "collect"
            && match &e.turbofish {
                Some(args) => matches!(args.args.first(),
                    Some(syn::GenericArgument::Type(syn::Type::Path(ty)))
                    if ty.path.segments.last().is_some_and(|s| s.ident == "Result")),
                None => self.result_tail == Some(e.method.span().byte_range().start),
            }
            && let syn::Expr::MethodCall(map) = e.receiver.as_ref()
            && map.method == "map"
            && map.args.len() == 1
            && let syn::Expr::Closure(c) = &map.args[0]
            && c.asyncness.is_none()
        {
            self.visit_expr(&map.receiver);
            let count = self.bound.len();
            self.visit_expr(&c.body);
            if count != self.bound.len() {
                self.edits.surround(
                    c.body.span().byte_range(),
                    "{let __wdb_frame=crate::__flow::Frame::default();__wdb_frame.finish((||{"
                        .into(),
                    "})())}",
                );
            }
            return;
        }
        // syn's attribute callback returns syn::Result<()> even when
        // there is no explicit return type in its source.
        if e.method == "parse_nested_meta"
            && e.args.len() == 1
            && let syn::Expr::Closure(c) = &e.args[0]
        {
            self.visit_expr(&e.receiver);
            self.closure(c, true);
        } else if e.method != "pre_exec" {
            visit::visit_expr_method_call(self, e)
        }
    }
    fn visit_expr_try(&mut self, t: &'a syn::ExprTry) {
        self.instrument_try(t);
        visit::visit_expr_try(self, t)
    }
}

impl Instrument {
    fn instrument_try(&mut self, t: &syn::ExprTry) {
        if let Some(&n) = self.sites.get(&t.question_token.span.byte_range().start) {
            self.bound.insert(n);
            self.edits.surround(
                t.span().byte_range(),
                format!("__wdb_frame.after({n},"),
                ")",
            );
            let (inject, factory) = if self.visitor {
                ("visitor", ",serde::de::Error::custom")
            } else {
                ("Operand::inject", "")
            };
            self.edits.surround(
                t.expr.span().byte_range(),
                format!("crate::__flow::{inject}("),
                &format!(",&__wdb_frame,{n}{factory})"),
            );
        }
    }
}

// Extra call sites are confined to local unit fixtures. Never unwind across a
// running process, FFI boundary, pre-exec hook or native maintenance driver.
fn allowed(target: &str, file: &str, owner: &str, test: &str) -> bool {
    if file == "xtask/src/abi.rs" && owner == "symbol" {
        return target == "xtask::xtask" && test == ABI_LOOKUP_TEST;
    }
    // The Result probe wraps each operand inline. Keep query_map's borrow
    // of the prepared statement alive through collect in one expression.
    if target == "weekend-sqlite-baseline::sqlite-comparator"
        && file == "tools/sqlite-baseline/src/sqlite.rs"
        && owner == "items"
    {
        return test == "tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch";
    }
    if file == "xtask/src/delivery.rs"
        && matches!(
            owner,
            "deserialize::visit_seq" | "deserialize::visit_map" | "deserialize::visit_f64"
        )
    {
        return target == "xtask::xtask"
            && test
                == "delivery::tests_artifacts::nested_json_keeps_every_member_and_rejects_duplicate_escaped_keys";
    }
    if owner.contains("visit_")
        || (file.ends_with("/discovery.rs")
            && !test.starts_with("catalog::")
            && !(target == "weekend-decision-inventory::weekend-decision-inventory"
                && test.starts_with("discovery::tests_local::")))
    {
        return false;
    }
    // Readiness callbacks can have a live supervisor. Only admit the
    // offline transcripts which check both stop and worker retirement.
    if target == "xtask::xtask" {
        match (file, owner) {
            ("xtask/src/assurance.rs", "ready_process") => {
                return test
                    == "assurance::tests_local::readiness_keeps_client_result_and_retires_the_worker";
            }
            ("xtask/src/windows_compatibility.rs", "loopback") => {
                return test
                    == "windows_compatibility::tests_artifacts::offline_loopback_requires_ready_address_and_clean_retirement";
            }
            _ => {}
        }
    }
    // The private consumer owns both loopback endpoints. Within the
    // scope admit only the two ? operations after serving.join().
    if target == "private-rust-consumer::private-rust-consumer"
        && file == "examples/rust_package/src/main.rs"
        && owner == "sync"
        && test == "tests_local::consumer_round_trip"
    {
        return true;
    }
    if file == "xtask/src/windows_process.rs" && owner == "drain" {
        return target == "xtask::xtask"
            && test
                == "windows_process::tests_artifacts::offline_inline_drain_tracks_every_source_and_sink_outcome";
    }
    if eligible(target, file, owner, test) {
        return true;
    }
    if target == "xtask::xtask" && local_fixture(test) {
        match file {
            "xtask/src/mutations/windows_receipt.rs"
                if owner == "coordinator" && test.starts_with("r1_plan::qualify::") =>
            {
                return true;
            }
            "xtask/src/trace_process.rs"
                if test.starts_with("maintenance_space::native::tests_workloads::") =>
            {
                return true;
            }
            "xtask/src/assurance.rs"
                if matches!(
                    owner,
                    "archive_source" | "new_private" | "unchanged" | "execute" | "pair"
                ) =>
            {
                return true;
            }
            _ => {}
        }
    }
    if target != "xtask::xtask" || !test.contains("::tests::") {
        return false;
    }
    match file {
        "xtask/src/macos_volume.rs" => {
            owner == "retry_detach"
                && test
                    == "macos_volume::tests::detach_retries_only_clean_busy_and_requires_a_clean_success"
        }
        "xtask/src/monthly_workload.rs" => {
            owner == "row"
                && test
                    == "monthly_workload::tests::revised_day_records_distinguish_receipt_resume_from_full_replay"
        }
        "xtask/src/study_upgrade.rs" => {
            owner == "fixture"
                && test
                    == "study_upgrade::tests::fixture_requires_one_native_binary_seam_and_preserves_public_oracles"
        }
        "xtask/src/qualification_net.rs" => matches!(owner, "ready_line" | "loopback_address"),
        "xtask/src/delivery.rs" => matches!(
            owner,
            "json" | "json_bytes" | "read_json" | "read_json_hashed"
        ),
        "xtask/src/assurance.rs" => {
            matches!(owner, "fresh" | "new_private" | "create" | "from_directory")
        }
        "xtask/src/support.rs" => matches!(
            owner,
            "hash_tree"
                | "hash_tree::visit"
                | "qualification_inventory"
                | "qualification_inventory::walk"
        ),
        "xtask/src/source_inventory.rs" => matches!(owner, "snapshot" | "walk" | "seeds"),
        "xtask/src/incident_recovery/verify.rs" => matches!(owner, "outcome" | "journals"),
        "xtask/src/snapshot_proof.rs" => owner == "receipt",
        "xtask/src/study_soak.rs" => owner == "parse",
        "xtask/src/resource_campaign.rs" => owner == "write_json",
        "xtask/src/helper_controls.rs" => owner == "external",
        "xtask/src/coordinator_recovery.rs" => owner == "retain",
        _ => false,
    }
}

pub(super) fn prepare(
    copy: &Path,
    inv: &Value,
    review: &Value,
    obs: &Value,
    target: &str,
    witnesses: &Value,
    focus: Focus<'_>,
) -> (Vec<Case>, Vec<(PathBuf, String)>) {
    let Some(prefix) = fixture_prefix(target) else {
        return (vec![], vec![]);
    };
    let mut pending = BTreeMap::<&str, BTreeMap<usize, usize>>::new();
    let mut cases = vec![];
    let mut tests = BTreeSet::new();
    for (site, d) in inv["decisions"].as_array().unwrap().iter().enumerate() {
        let r = &review["records"][site];
        assert_eq!(r["id"], d["id"]);
        if !scope().includes(r) || protected_region(d) {
            continue;
        }
        if d["target"] != target || r["tooling_tier"] != "A" || d["kind"] != "try_propagation" {
            continue;
        }
        if focus.open_only && r["disposition"] != "G" {
            continue;
        }
        let pinned = bindings(r, LEDGER);
        if pinned.is_none() && r["disposition"] != "G" {
            continue;
        }
        let file = d["location"]["file"].as_str().unwrap();
        if target == super::super::FUZZ
            && file != "fuzz/src/typed.rs"
            && !super::super::fuzz_include(file)
        {
            continue;
        }
        let owner = d["owner"].as_str().unwrap();
        let Some(first) = obs["rows"][d["id"].as_str().unwrap()]["1"].as_str() else {
            assert!(pinned.is_none(), "missing success observation {}", d["id"]);
            continue;
        };
        let mut selected = focus
            .prioritize(leads(witnesses, d["id"].as_str().unwrap(), Some("1")))
            .into_iter()
            .filter(|t| allowed(target, file, owner, t))
            .take(4)
            .collect::<Vec<_>>();
        if let Some(items) = &pinned {
            assert_eq!(items.len(), 1);
            assert!(flow_binding::valid(items[0].0));
            selected = vec![items[0].1.to_owned()];
        } else if selected.is_empty() {
            let test = witnesses["rows"][d["id"].as_str().unwrap()]["1"]
                .as_str()
                .unwrap_or(first);
            selected.push(test.to_owned());
        }
        if !selected.iter().all(|t| allowed(target, file, owner, t)) {
            assert!(pinned.is_none(), "unsupported site {}", d["id"]);
            continue;
        }
        pending
            .entry(file)
            .or_default()
            .insert(span(&d["location"]).start, site);
        tests.extend(
            selected
                .iter()
                .map(|t| t.rsplit("::").next().unwrap().to_owned()),
        );
        cases.push(Case {
            site,
            slot: 0,
            tests: selected,
            change: "propagate",
            required: pinned.is_some(),
        });
    }
    let mut originals = vec![];
    if cases.is_empty() {
        return (cases, originals);
    }
    let entry = inv["targets"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["target"] == target)
        .unwrap()["entry"]
        .as_str()
        .unwrap();
    let mut bound = BTreeSet::new();
    for file in inv["files"]
        .as_object()
        .unwrap()
        .keys()
        .filter(|f| fixture_module(target, prefix, f))
    {
        let path = copy.join(file);
        let src = fs::read_to_string(&path).unwrap();
        let mut edit = Instrument {
            sites: pending.remove(file.as_str()).unwrap_or_default(),
            calendar: file == "tools/monthly_workload.rs",
            delivery: file == "xtask/src/delivery.rs",
            inline_reader: file == "xtask/src/windows_process.rs",
            controller: match file.as_str() {
                "xtask/src/study_upgrade.rs" => Some(("run", Controller::NativeUpgrade)),
                "xtask/src/assurance.rs" => Some(("ready_process", Controller::Readiness)),
                "xtask/src/windows_compatibility.rs" => Some(("loopback", Controller::Readiness)),
                "examples/study_progress.rs" | "examples/rust_package/src/main.rs" => {
                    Some(("sync", Controller::Joined))
                }
                "apps/weekend-replicate/examples/live_month/native.rs" => {
                    Some(("send", Controller::Shipment))
                }
                _ => None,
            },
            scripted: match file.as_str() {
                "xtask/src/maintenance_space.rs" if cfg!(target_os = "macos") => {
                    Some("ready_process")
                }

                "tools/sqlite-baseline/src/sqlite.rs" => Some("query_row"),
                "examples/rust_package/src/main.rs" => Some("update"),
                "xtask/src/incident_recovery.rs" => Some("service"),
                "xtask/src/apfs_exhaustion.rs" if cfg!(target_os = "macos") => Some("apfs_phase"),
                "xtask/src/snapshot_upgrade.rs" if cfg!(target_os = "macos") => Some("serve"),
                "xtask/src/quota_writeback.rs" => Some("held_fixture"),
                "xtask/src/quota_host.rs" => Some("cleanup_with"),
                "fuzz/src/typed.rs" => Some("read"),
                "xtask/src/r1_plan/qualify/bundle/candidate.rs" => Some("check"),
                "xtask/src/windows_quota.rs" | "xtask/src/windows_compatibility.rs" => {
                    Some("and_then")
                }
                "xtask/src/supervise.rs" => Some("proc_stats"),
                "xtask/src/windows_volume.rs" | "xtask/src/macos_volume.rs" => Some("with_volume"),
                _ => None,
            },
            infer_callbacks: prefix == "examples/"
                || file == "tools/monthly_workload.rs"
                || matches!(
                    file.as_str(),
                    "xtask/src/coverage.rs"
                        | "xtask/src/delivery_matrix.rs"
                        | "xtask/src/windows_faults.rs"
                        | "xtask/src/apfs_exhaustion.rs"
                ),
            tests: tests.clone(),
            ..Default::default()
        };
        let instrumented = super::super::fixture_source(file, &src, inv);
        let syntax = syn::parse_file(&instrumented).unwrap();
        edit.visit_file(&syntax);
        edit.abi_lookup(target, file, &syntax);
        bound.extend(edit.bound);
        if edit.edits.wraps.is_empty()
            && file != entry
            && instrumented == src
            && target != super::super::FUZZ
        {
            continue;
        }
        let mut output = edit.edits.emit(&instrumented);
        if file == "xtask/src/quota_host.rs" && cfg!(target_os = "linux") {
            output.push_str(r#"
                pub(crate) fn unsupported_pair() -> [impl std::fmt::Display + 'static; 2] {
                    [Unsupported("first missing tool".into()), Unsupported("second missing tool".into())]
                }
            "#);
        }
        if file == "xtask/src/replica_progress.rs" {
            // Render the original unit variants only in the instrumented
            // binary. Keep the enum private and compare the full variant.
            output.push_str(
                r#"
                impl std::fmt::Display for Rejection {
                    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                        std::fmt::Debug::fmt(self, f)
                    }
                }
                pub(crate) fn replay_pair() -> [impl std::fmt::Display + 'static; 2] {
                    [Rejection::Timeout, Rejection::DigestConflict]
                }
            "#,
            );
        }
        if file == entry {
            output.push_str("\n#[allow(dead_code)] mod __flow {\n");
            output.push_str(include_str!("flow_probe.rs"));
            output.push_str("fn target_faults<E: 'static>() -> Option<Faults<E>> {");
            output.push_str(match target {
                // TOML's Display includes a trailing newline. Compare every
                // byte of the real rendering instead of trimming a residual.
                "xtask::xtask" => {
                    r#"
                    #[cfg(target_os = "linux")]
                    {
                        let [a,b] = crate::quota_host::unsupported_pair();
                        if let Some(pair) = pair(a,b) {
                            return Some(pair);
                        }
                    }
                    if std::any::TypeId::of::<E>() == std::any::TypeId::of::<toml::de::Error>() {
                        let error = <toml::de::Error as serde::de::Error>::custom::<&str>;
                        return pair(error("first TOML trial"), error("second TOML trial"));
                    }
                    if std::any::TypeId::of::<E>() == std::any::TypeId::of::<libloading::Error>() {
                        use libloading::Error::{DlOpenUnknown, InteriorZeroElements};
                        return pair(DlOpenUnknown, InteriorZeroElements);
                    }
                    let [a,b] = crate::replica_progress::replay_pair();
                    pair(a,b)
                "#
                }
                // The typed record's accessors return engine errors. Their
                // owner wraps those variants in schema::Error::Engine via ?.
                "weekend-db::typed" => {
                    r#"
                    use weekend_db::{Error as Engine, schema::Error};
                    if let Some(mut faults) = pair::<E,_>(Engine::Exhausted, Engine::ForeignStore) {
                        faults.labels = [Engine::Exhausted, Engine::ForeignStore]
                            .map(|e| Error::Engine(e).to_string());
                        return Some(faults);
                    }
                    pair(Error::ReservedField(909), Error::UnknownField(910))
                "#
                }
                "typed-renamed-consumer::typed-renamed-consumer" => {
                    "pair(db::Error::UniqueViolation(17),db::Error::UniqueViolation(19))"
                }
                "monthly-workload::monthly-workload"
                | super::super::FUZZ
                | "private-rust-consumer::private-rust-consumer" => {
                    r#"
                    use weekend_db::Error;
                    use weekend_db_typed::Error::UniqueViolation;
                    pair(UniqueViolation(17),UniqueViolation(19))
                        .or_else(||pair(Error::Exhausted,Error::ForeignStore))
                    "#
                }
                "weekend-db::crdt_policy_migration"
                | "weekend-resource-envelope::weekend-compound-resource"
                | "weekend-db::study_progress"
                | "weekend-db::storage_lifecycle"
                | "weekend-db::recovery_scale"
                | "weekend-replicate::live_month" => {
                    "use weekend_db::Error; pair(Error::Exhausted, Error::ForeignStore)"
                }
                _ => "None",
            });
            output.push('}');
            output.push_str(
                "fn other_error(_ty:std::any::TypeId,text:&'static str)->Box<dyn std::any::Any>{",
            );
            let standalone = matches!(
                prefix,
                RESOURCE
                    | "crates/weekend-db-typed/tests/renamed/src/"
                    | "examples/"
                    | "apps/weekend-replicate/examples/"
                    | "tools/soak/src/"
                    | "tools/monthly_workload.rs"
                    | "tools/serialization-scale/examples/"
                    | "tools/serialization-scale/src/"
            );
            if target != super::super::FUZZ && !standalone {
                output.push_str("if _ty==std::any::TypeId::of::<serde_json::Error>(){return Box::new(serde_json::Error::io(std::io::Error::other(text)))}");
            }
            if target == "xtask::xtask" {
                output.push_str(
                    r#"
                    if _ty==std::any::TypeId::of::<regex::Error>() {
                        return Box::new(regex::Error::Syntax(text.into()));
                    }
                "#,
                );
            }
            if target.starts_with("weekend-sqlite-") {
                output.push_str("if _ty==std::any::TypeId::of::<rusqlite::Error>(){return Box::new(rusqlite::Error::ToSqlConversionFailure(text.into()))}");
            }
            output.push_str(
                if target == super::super::FUZZ || target.starts_with("weekend-decision-") {
                    "Box::new(syn::Error::new(proc_macro2::Span::call_site(),text))"
                } else if standalone {
                    "Box::new(text)"
                } else {
                    "Box::new(anyhow::Error::msg(text))"
                },
            );
            output.push_str("}\n}\n");
        }
        super::super::stage(copy, target, file, output);
        originals.push((path, src));
    }
    cases.retain(|c| bound.contains(&c.site));
    (cases, originals)
}

fn verdict(status: &str, err: &str, site: usize, mode: usize) -> bool {
    let event = ["continued", "propagated", "continued", "substituted"][mode];
    let key = format!("{site}/{mode}");
    let marker = format!("WDB_REPLAY_APPLIED {key}");
    let expected = format!("WDB_FLOW {key} {event}");
    let events = err
        .lines()
        .filter(|l| l.starts_with("WDB_"))
        .collect::<Vec<_>>();
    if events != [marker.as_str(), expected.as_str()] {
        return false;
    }
    if mode < 2 {
        status == "survived" && !err.contains("panicked at ")
    } else {
        status == "assertion"
            && err.split_once(&expected).is_some_and(|(_, tail)| {
                tail.lines().any(|l| {
                    l.starts_with("assertion ") && l.ends_with(&format!("WDB_OWNER_RESIDUAL {key}"))
                })
            })
    }
}

// A later failure must be distinguishable from the injected error. Bind
// the diagnostic in the ledger, without storing arbitrary fixture output.
fn check_flow(status: &str, err: &str, site: usize, mode: usize, binding: &mut String) -> bool {
    if mode == 3 {
        let key = format!("WDB_FLOW {site}/3 substituted-at-return");
        if err.lines().any(|line| line == key) {
            let normalized = err.replacen(&key, &format!("WDB_FLOW {site}/3 substituted"), 1);
            if !verdict(status, &normalized, site, mode) {
                return false;
            }
            binding.insert_str(0, "exit-");
            return true;
        }
    }
    if mode == 0 || mode == 2 {
        let prefix = format!("WDB_FLOW {site}/{mode} later ");
        if let Some(raw) = err.lines().find_map(|l| l.strip_prefix(&prefix)) {
            let Ok(message) = serde_json::from_str::<String>(raw) else {
                return false;
            };
            if message.trim().is_empty()
                || message.contains("WDB propagation sentinel")
                || message.contains("WDB substituted residual")
            {
                return false;
            }
            let digest = format!("later-{:x}", Sha256::digest(message.as_bytes()));
            if mode == 0 {
                *binding = digest;
            } else if digest != *binding {
                return false;
            }
            let normalized = err.replacen(
                &format!("{prefix}{raw}"),
                &format!("WDB_FLOW {site}/{mode} continued"),
                1,
            );
            return verdict(status, &normalized, site, mode);
        }
        if mode == 2 && binding != "propagate" {
            return false;
        }
    }
    verdict(status, err, site, mode)
}

#[test]
fn later_failure_must_match_the_unmodified_return() {
    let baseline = "WDB_REPLAY_APPLIED 12/0\nWDB_FLOW 12/0 later \"missing report\"\n";
    let swallowed = "WDB_REPLAY_APPLIED 12/2\nWDB_FLOW 12/2 later \"missing report\"\nassertion failed: WDB_OWNER_RESIDUAL 12/2\n";
    let mut op = "propagate".to_owned();
    assert!(check_flow("survived", baseline, 12, 0, &mut op));
    assert!(check_flow("assertion", swallowed, 12, 2, &mut op));
    for bad in [
        "different",
        "",
        "WDB propagation sentinel",
        "WDB substituted residual",
    ] {
        assert!(!check_flow(
            "assertion",
            &swallowed.replace("missing report", bad),
            12,
            2,
            &mut op
        ));
    }
    assert!(!check_flow(
        "assertion",
        &swallowed.replace("later \"missing report\"", "continued"),
        12,
        2,
        &mut op
    ));
    assert!(!check_flow(
        "assertion",
        swallowed,
        12,
        2,
        &mut "propagate".to_owned()
    ));
}

pub(super) fn exercise(
    runner: &Runner<'_>,
    case: &Case,
    inv: &Value,
    lane: usize,
    test: &str,
) -> Value {
    let site = case.site;
    let mut outcomes = vec![];
    let mut binding = "propagate".to_owned();
    for mode in 0..4 {
        let (status, err) = runner.trial(
            test,
            Some(&format!("{site}/{mode}")),
            &format!("flow{lane}"),
        );
        let ok = check_flow(status, &err, site, mode, &mut binding);
        if case.required {
            assert!(
                ok,
                "lost {site}/{mode} {test}: {status} {}",
                err.chars().take(280).collect::<String>()
            );
        }
        outcomes.push(json!([status, ok]));
        if !ok {
            break;
        }
    }
    json!({"id":inv["decisions"][site]["id"],"test":test,"outcomes":outcomes,"binding":binding})
}

// The verdict parser and process supervisor must agree. An assertion from the
// original test, including an unwrap after an unexpected error, cannot stand in
// for either mutation control.
#[test]
fn return_substitution_is_distinct_from_an_operand_fault() {
    let err = "WDB_REPLAY_APPLIED 5/3\nWDB_FLOW 5/3 substituted-at-return\nassertion failed: WDB_OWNER_RESIDUAL 5/3\n";
    let mut binding = "propagate".to_owned();
    for bad in [
        err.repeat(2),
        err.replace("5/3", "5/2"),
        err.replace("RESIDUAL", "OTHER"),
    ] {
        assert!(!check_flow("assertion", &bad, 5, 3, &mut binding));
    }
    assert!(!check_flow("survived", err, 5, 3, &mut binding));
    assert_eq!(binding, "propagate");
    assert!(check_flow("assertion", err, 5, 3, &mut binding));
    assert_eq!(binding, "exit-propagate");
    assert!(flow_binding::valid(&binding));
}

#[test]
fn only_the_expected_return_and_named_failure_count() {
    let activation = "WDB_REPLAY_APPLIED 12/2\n";
    let flow = "WDB_FLOW 12/2 continued\n";
    let panic = "assertion `left == right` failed: WDB_OWNER_RESIDUAL 12/2\n";
    let actual = format!("{activation}{flow}{panic}");
    assert!(verdict("assertion", &actual, 12, 2));
    for bad in [
        actual.replace("12/2", "13/2"),
        actual.replace("continued", "propagated"),
        actual.replace("WDB_OWNER_RESIDUAL", "different"),
        format!("{activation}{actual}"),
        format!("{flow}{activation}{panic}"),
        format!("{activation}{panic}{flow}"),
    ] {
        assert!(!verdict("assertion", &bad, 12, 2));
    }
    for status in ["survived", "inactive", "unwrap", "other-failure", "invalid"] {
        assert!(!verdict(status, &actual, 12, 2));
    }
    assert!(!verdict(
        "assertion",
        &actual.replace("12/2", "12/3"),
        12,
        3
    ));
    let good = "WDB_REPLAY_APPLIED 12/1\nWDB_FLOW 12/1 propagated\n";
    assert!(verdict("survived", good, 12, 1));
    assert!(!verdict("survived", &format!("{good}panicked at x"), 12, 1));
    assert!(!verdict(
        "survived",
        &good.replace("propagated", "continued"),
        12,
        1
    ));
}

#[test]
fn collected_elements_have_a_different_boundary_from_the_caller() {
    let src = "fn load()->Result<Vec<u8>> { let a=rows.map(|x| Ok(check(x)?)).collect::<Result<_>>()?; let _=it.map(|x| Some(read(x)?)).collect::<Vec<_>>(); Ok(a) }";
    let mut edit = Instrument {
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1]));
    let out = edit.edits.emit(src);
    assert_eq!(out.matches("Frame::default()").count(), 2);
    syn::parse_file(&out).unwrap();
}

#[test]
fn only_the_direct_result_tail_infers_an_untyped_collection() {
    let src = r#"
        fn load() -> Result<Vec<u8>> {
            let ignored: Option<Vec<_>> = xs.map(|x| Some(optional(x)?)).collect();
            let _ = || { xs.map(|x| Some(optional(x)?)).collect() };
            let _ = (|| -> Result<_> { xs.map(|x| Ok(inner(x)?)).collect() })();
            rows.map(|x| { let value = check(x)?; Ok(value) }).collect()
        }
        fn skip() -> Option<Vec<u8>> { rows.map(|x| Some(optional(x)?)).collect() }
    "#;
    let mut edit = Instrument {
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([2, 3]));
    let out = edit.edits.emit(src);
    assert_eq!(out.matches("Frame::default()").count(), 4);
    syn::parse_file(&out).unwrap();
}

#[test]
fn detach_replay_only_admits_the_scripted_retry_callback() {
    let check = |owner, test| allowed("xtask::xtask", "xtask/src/macos_volume.rs", owner, test);
    let fixture =
        "macos_volume::tests::detach_retries_only_clean_busy_and_requires_a_clean_success";
    assert!(check("retry_detach", fixture));
    assert!(!check("detach", fixture));
    assert!(!check("retry_detach", "macos_volume::tests::another"));
}

#[test]
fn process_table_callbacks_are_local_to_the_synchronous_reader() {
    let src = "fn table() -> Result<()> {
        proc_stats(|pid, bytes| { parse(pid, bytes)?; Ok(()) })?;
        spawn(|pid, bytes| { parse(pid, bytes)?; Ok(()) });
        Ok(())
    }";
    let mut edit = Instrument {
        scripted: Some("proc_stats"),
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1]));
    let output = edit.edits.emit(src);
    assert_eq!(output.matches("__wdb_pending.retired(").count(), 1);
    assert_eq!(output.matches("__wdb_frame.callback(").count(), 1);
    syn::parse_file(&output).unwrap();
}

#[test]
fn trait_defaults_bind_only_inside_supported_return_frames() {
    let src = "trait Inspect {
        fn required(&self) -> Result<()>;
        fn rss(&self) -> Result<u64> { Ok(read()?.parse()?) }
        fn optional(&self) -> Option<u64> { Some(read()?) }
        async fn deferred(&self) -> Result<()> { poll()?; Ok(()) }
    }";
    let mut edit = Instrument {
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1]));
    let out = edit.edits.emit(src);
    assert_eq!(out.matches("Frame::default()").count(), 1);
    syn::parse_file(&out).unwrap();
}

#[test]
fn immediate_result_closures_stop_before_the_callers_cleanup() {
    let src = "fn job() -> Result<()> { let r = (|| { stage()?; Ok(()) })(); let _ = (|| { other()?; None })(); cleanup()?; r }";
    let mut edit = Instrument {
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 2]));
    let out = edit.edits.emit(src);
    assert_eq!(out.matches("Frame::default()").count(), 2);
    syn::parse_file(&out).unwrap();
}

#[test]
fn visitor_factories_stay_inside_the_nested_serde_return() {
    let src = "impl Decoder {
        fn deserialize() -> Result<()> {
            impl V {
                fn visit_seq() -> Result<()> { read()?; Ok(()) }
                fn other() -> Result<()> { parse()?; Ok(()) }
            }
            Ok(())
        }
    }";
    let mut edit = Instrument {
        delivery: true,
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    let out = edit.edits.emit(src);
    syn::parse_file(&out).unwrap();
    assert_eq!(out.matches("Frame::default()").count(), 2);
    assert_eq!(out.matches("serde::de::Error::custom").count(), 1);
    assert!(out.contains("visitor(read(),"));
    assert!(out.contains("Operand::inject(parse(),"));
    assert!(!allowed(
        "xtask::xtask",
        "xtask/src/delivery.rs",
        "deserialize::visit_seq",
        "delivery::tests::other"
    ));
}

#[test]
fn quota_cleanup_waits_for_the_transcript_and_skips_unrelated_callbacks() {
    let src = "fn run()->Result<()> {
        cleanup_with(s, |op| match op { Read => Ok(read()?), _ => Ok(()) }, || pause());
        scratch.as_ref().map(|s| { retire(s)?; cleanup() });
        other.as_ref().map(|s| { unrelated(s)?; cleanup() });
        Ok(())
    }";
    let mut edit = Instrument {
        scripted: Some("cleanup_with"),
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    let out = edit.edits.emit(src);
    syn::parse_file(&out).unwrap();
    assert_eq!(edit.bound, BTreeSet::from([0, 1]));
    assert_eq!(out.matches(".callback(").count(), 2);
    assert_eq!(out.matches(".retired(").count(), 2);
}

#[test]
fn scripted_return_boundaries_do_not_spread_to_unrelated_callbacks() {
    let src = "fn execute()->Result<()> { a.serve(|x|{ x.first()?; x.finish() })?; a.other(|x|{ x.second()?; x.finish() })?; Ok(()) }";
    let mut edit = Instrument {
        scripted: Some("serve"),
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (pos, _))| (pos, i))
            .collect(),
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1, 3]));
    let result = edit.edits.emit(src);
    assert_eq!(result.matches("Frame::default()").count(), 2);
    assert_eq!(result.matches(".retired(").count(), 1);
    assert_eq!(result.matches(".callback(").count(), 1);
    syn::parse_file(&result).unwrap();
}

#[test]
fn abi_lookup_only_observes_the_reviewed_rust_method_after_the_real_call() {
    const TARGET: &str = "xtask::xtask";
    const FILE: &str = "xtask/src/abi.rs";
    let method = "unsafe fn symbol<T: Copy>(&self, name: &[u8]) -> Result<T> {
        Ok(*unsafe { self.library.get::<T>(name) }?)
    }";
    let original = format!("impl Api {{ {method} }}");
    let check = |src: &str, target: &str, file: &str, test: &str| {
        let syntax = syn::parse_file(src).unwrap();
        let mut probe = Instrument {
            sites: src
                .match_indices('?')
                .enumerate()
                .map(|(i, (at, _))| (at, i))
                .collect(),
            tests: BTreeSet::from([test.rsplit("::").next().unwrap().to_owned()]),
            ..Default::default()
        };
        probe.visit_file(&syntax);
        assert!(probe.bound.is_empty());
        probe.abi_lookup(target, file, &syntax);
        let out = probe.edits.emit(src);
        syn::parse_file(&out).unwrap();
        (probe.bound, out)
    };
    assert!(allowed(TARGET, FILE, "symbol", ABI_LOOKUP_TEST));
    let other_test = "abi::tests_artifacts::only_failed_cleanup_emits_a_release_diagnostic";
    for (target, file, test) in [
        (TARGET, FILE, other_test),
        ("other::bin", FILE, ABI_LOOKUP_TEST),
        (TARGET, "xtask/src/other.rs", ABI_LOOKUP_TEST),
    ] {
        assert_eq!(check(&original, target, file, test).1, original);
    }
    assert!(!allowed(TARGET, FILE, "symbol", other_test));
    assert!(!allowed("other::bin", FILE, "symbol", ABI_LOOKUP_TEST));
    for changed in [
        method.to_owned(),
        original.replace("impl Api", "impl Other"),
        original.replace("impl Api", "impl Trait for Api"),
        original.replace("unsafe fn", "unsafe extern \"C\" fn"),
        original.replace("fn symbol", "fn other"),
        original.replace("Ok(*unsafe", "before()?; Ok(*unsafe"),
        original.replace("self.library", "self.alternate"),
    ] {
        assert_eq!(check(&changed, TARGET, FILE, ABI_LOOKUP_TEST).1, changed);
    }
    let neighbors = format!(
        "{original} impl Api {{ unsafe fn other() -> Result<()> {{ nested()?; Ok(()) }} }}"
    );
    let (bound, source) = check(&neighbors, TARGET, FILE, ABI_LOOKUP_TEST);
    assert_eq!(bound, BTreeSet::from([0]));
    assert_eq!(source.matches("self.library.get::<T>(name)").count(), 1);
    assert!(source.contains("Operand::inject(unsafe { self.library.get::<T>(name) }"));
    assert!(source.contains("nested()?"));
}

#[test]
fn inferred_callbacks_and_observed_alias_have_separate_return_frames() {
    let src = "fn f() -> Observed<()> { write(tx, |t| { put(t)?; Ok(()) })?; let _ = |t| { other(t)?; None }; Ok(()) }";
    let mut edit = Instrument {
        infer_callbacks: true,
        sites: src
            .match_indices('?')
            .enumerate()
            .map(|(i, (at, _))| (at, i))
            .collect(),
        ..Default::default()
    };
    let mut restricted = Instrument {
        sites: edit.sites.clone(),
        ..Default::default()
    };
    restricted.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(restricted.bound, BTreeSet::from([1]));
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1]));
    let out = edit.edits.emit(src);
    assert_eq!(out.matches("Frame::default()").count(), 2);
    syn::parse_file(&out).unwrap();
}

#[test]
fn only_the_selected_callback_can_defer_to_its_controller() {
    for (kind, source, expected) in [
        (
            Controller::Joined,
            r#"
            thread::scope(|scope| {
                let server = scope.spawn(|| -> Result<()> { worker()?; Ok(()) });
                unrelated()?;
                server.join().map_err(|_| Error::Panic)??;
                result.map(|_| ())
            })
        "#,
            vec![2, 3],
        ),
        (
            Controller::Readiness,
            r#"
            std::thread::scope(|scope| {
                let worker = scope.spawn(|| supervisor()?);
                let ignored = (|| { other()?; action() })();
                let outcome = (|| { let line = ready_line()?; action(parse(line)?) })();
                stop();
                (outcome, worker.join())
            })
        "#,
            vec![2, 3],
        ),
        (
            Controller::NativeUpgrade,
            r#"
            let other = |c| { worker(c)?; copy_tree(c) };
            let native = |c| { worker(c)?; copy_tree(c) };
            native(c)
        "#,
            vec![1],
        ),
        (
            Controller::Shipment,
            r#"
            let pipe = Pipe {
                other: Some(|| { skip()?; Ok(()) }),
                before_first_reply: Some(|| { joined_writer()?; Ok(()) }),
            };
            ship(pipe)
        "#,
            vec![1],
        ),
    ] {
        let src = format!("fn run()->Result<()> {{ {source} }}");
        for owner in ["run", "other"] {
            let mut edit = Instrument {
                controller: Some((owner, kind)),
                sites: src
                    .match_indices('?')
                    .enumerate()
                    .map(|(i, (at, _))| (at, i))
                    .collect(),
                ..Default::default()
            };
            edit.visit_file(&syn::parse_file(&src).unwrap());
            let out = edit.edits.emit(&src);
            if owner == "run" {
                assert_eq!(edit.bound, expected.iter().copied().collect());
                assert_eq!(out.matches("__wdb_frame.callback(").count(), 1);
                assert_eq!(out.matches("__wdb_pending.retired(").count(), 1);
                syn::parse_file(&out).unwrap();
            } else {
                assert_eq!(out, src);
            }
        }
    }
}

#[test]
fn propagation_admits_only_the_reviewed_sqlite_and_supervisor_inputs() {
    for (target, file, owner, expected) in [
        (
            "weekend-sqlite-baseline::sqlite-comparator",
            "tools/sqlite-baseline/src/sqlite.rs",
            "items",
            "tests_local::sqlite_versions_retain_untouched_keys_and_the_final_batch",
        ),
        (
            "xtask::xtask",
            "xtask/src/assurance.rs",
            "ready_process",
            "assurance::tests_local::readiness_keeps_client_result_and_retires_the_worker",
        ),
        (
            "xtask::xtask",
            "xtask/src/windows_compatibility.rs",
            "loopback",
            "windows_compatibility::tests_artifacts::offline_loopback_requires_ready_address_and_clean_retirement",
        ),
    ] {
        assert!(allowed(target, file, owner, expected));
        assert!(!allowed(target, file, owner, &format!("{expected}_other")));
    }
}

#[test]
fn nested_try_sites_belong_to_their_own_return_boundary() {
    let src = "fn f() -> Result<()> { outer(inner()?)?; let _ = || other()?; let _ = async { later()? }; cmd.pre_exec(unsafe_call()?); let _ = || -> Result<()> { typed()?; Ok(()) }; attr.parse_nested_meta(|meta| { meta.value()?; Ok(()) })?; Ok(()) }";
    let sites = src
        .match_indices('?')
        .enumerate()
        .map(|(n, (offset, _))| (offset, n))
        .collect();
    let mut edit = Instrument {
        sites,
        ..Default::default()
    };
    edit.visit_file(&syn::parse_file(src).unwrap());
    assert_eq!(edit.bound, BTreeSet::from([0, 1, 5, 6, 7]));
    let output = edit.edits.emit(src);
    assert_eq!(output.matches("Operand::inject(").count(), 5);
    assert_eq!(output.matches("Frame::default()").count(), 3);
    syn::parse_file(&output).unwrap();
}

pub(super) fn complete(row: &Value) -> bool {
    row["outcomes"]
        == json!([
            ["survived", true],
            ["survived", true],
            ["assertion", true],
            ["assertion", true]
        ])
}

#[test]
#[ignore = "requires propagation exploration on both profiles of the same source"]
fn compare() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/r1");
    let inv = read(&root.join("review/inventory.json"));
    let rev = read(&root.join("review/review.json"));
    assert_eq!(inv["source_set_sha256"], rev["source_set_sha256"]);
    let runs = ["debug", "release"].map(|profile| {
        let dir = root.join(scope().directory()).join(profile);
        let obs = read(
            &root
                .join("observed")
                .join(profile)
                .join("observations.json"),
        );
        let results = read(&dir.join("propagation.json"));
        for report in [&obs, &results] {
            assert_eq!(report["profile"], profile);
            assert_eq!(report["probe"], super::super::fingerprint());
            assert_eq!(report["source"], inv["source_set_sha256"]);
        }
        assert_eq!(results["observations"], digest(&obs));
        scope().verify(&results);
        assert_eq!(obs["host"], host());
        assert_eq!(results["runner"], runner_hash());
        (obs, results)
    });
    let [mut debug, mut release] = runs.each_ref().map(|(obs, results)| {
        let mut by_id = BTreeMap::new();
        for row in results["cases"].as_array().unwrap() {
            let id = row["id"].as_str().unwrap();
            assert!(obs["rows"][id]["1"].is_string());
            assert!(by_id.insert(id, row).is_none(), "duplicate site {id}");
        }
        by_id
    });
    let mut proposed = BTreeMap::new();
    let mut counts = BTreeMap::<_, usize>::new();
    let mut report = String::from("id\twork\tdebug\trelease\treason\n");
    let decisions = inv["decisions"].as_array().unwrap();
    let records = rev["records"].as_array().unwrap();
    assert_eq!(decisions.len(), records.len());
    for (d, r) in decisions.iter().zip(records) {
        assert_eq!(d["id"], r["id"]);
        if !scope().includes(r) {
            continue;
        }
        let pinned = bindings(r, LEDGER);
        if r["tooling_tier"] != "A" || (r["disposition"] != "G" && pinned.is_none()) {
            continue;
        }
        let id = d["id"].as_str().unwrap();
        let coverage = runs.each_ref().map(|(obs, _)| {
            let codes = obs["rows"][id]
                .as_object()
                .into_iter()
                .flat_map(|m| m.keys())
                .map(|n| n.parse().unwrap())
                .collect::<Vec<_>>();
            super::super::check::classify(d, &codes)
        });
        let reason = if d["kind"] != "try_propagation" {
            "other contract"
        } else if let (Some(a), Some(b)) = (debug.remove(id), release.remove(id)) {
            if !complete(a) || !complete(b) {
                "incomplete trial"
            } else if a["test"] != b["test"] || a["binding"] != b["binding"] {
                "different fixtures"
            } else {
                let test = a["test"].as_str().unwrap();
                assert!(allowed(
                    d["target"].as_str().unwrap(),
                    d["location"]["file"].as_str().unwrap(),
                    d["owner"].as_str().unwrap(),
                    test
                ));
                if let Some(entries) = &pinned {
                    assert_eq!(*entries, [(a["binding"].as_str().unwrap(), test)]);
                    "reviewed"
                } else {
                    proposed.insert(id, format!("{}={test}", a["binding"].as_str().unwrap()));
                    "review candidate"
                }
            }
        } else if runs.iter().any(|(o, _)| !o["rows"][id]["1"].is_string()) {
            "needs successful operand"
        } else {
            "needs separate fixture"
        };
        if pinned.is_some() {
            assert_eq!(reason, "reviewed", "{id}");
        }
        *counts.entry(reason).or_default() += 1;
        if pinned.is_none() {
            let work = r["suggestion"]["work"].as_str().unwrap();
            report.push_str(&format!(
                "{id}\t{work}\t{}\t{}\t{reason}\n",
                coverage[0], coverage[1]
            ));
        }
    }
    assert!(
        debug.is_empty() && release.is_empty(),
        "out-of-scope results"
    );
    println!("Propagation comparison {counts:?}");
    fs::write(
        root.join(scope().directory())
            .join("propagation-candidates.json"),
        serde_json::to_vec_pretty(&proposed).unwrap(),
    )
    .unwrap();
    fs::write(root.join(scope().directory()).join("open.tsv"), report).unwrap();
}

#[allow(dead_code)]
mod standard_errors {
    include!("flow_probe.rs");
    fn target_faults<E: 'static>() -> Option<Faults<E>> {
        None
    }
    fn other_error(_: std::any::TypeId, text: &'static str) -> Box<dyn std::any::Any> {
        Box::new(text)
    }

    #[test]
    fn retirement_delivers_the_callback_error_even_when_cleanup_fails() {
        use std::panic::AssertUnwindSafe;
        let pending = Pending::default();
        let frame = Frame::default();
        frame.selected.set(Some((7, 1)));
        frame
            .labels
            .set(Some(["callback".into(), "substitute".into()]));
        assert_eq!(
            frame.callback(&pending, Err::<(), _>("callback")),
            Err("callback")
        );
        let failure = catch_unwind(AssertUnwindSafe(|| {
            pending.retired(Err::<(), _>("cleanup"))
        }))
        .unwrap_err();
        let Returned(site, mode, continued, message, _) = *failure.downcast::<Returned>().unwrap();
        assert_eq!((site, mode, continued), (7, 1, false));
        assert_eq!(message.as_deref(), Some(EXPECTED));
        assert_eq!(pending.retired(42), 42);
    }

    #[test]
    fn concrete_pairs_require_the_exact_type_and_distinct_labels() {
        assert!(pair::<u16, _>(1u8, 2u8).is_none());
        assert!(pair::<u8, _>(1u8, 1u8).is_none());
        let f = pair::<u8, _>(1u8, 2u8).unwrap();
        assert_eq!(f.labels, ["1", "2"]);
        assert_eq!((f.expected, f.substituted), (1, Some(2)));
    }

    #[test]
    fn single_label_operands_need_a_distinct_return_control() {
        fn check<E: std::error::Error + 'static>() {
            let fault = faults::<E>().unwrap();
            assert!(fault.substituted.is_none());
            assert_eq!(fault.labels, [fault.expected.to_string(), OTHER.to_owned()]);
            assert!(later(&fault.labels[0]));
        }
        check::<std::path::StripPrefixError>();
        check::<std::num::TryFromIntError>();
        check::<std::fmt::Error>();
        check::<std::env::JoinPathsError>();
        check::<std::time::SystemTimeError>();
        check::<std::string::FromUtf16Error>();
        check::<std::ffi::FromBytesUntilNulError>();
        assert!(single::<String, _>("").is_none());
        assert!(single::<String, _>(String::from(OTHER)).is_none());
        assert!(single::<u8, _>(12u16).is_none());
    }

    #[test]
    fn real_error_pairs_remain_distinct_after_boxed_conversion() {
        fn check<E: std::error::Error + 'static>() {
            let pair = faults::<E>().unwrap();
            let errors: [Box<dyn std::error::Error>; 2] =
                [Box::new(pair.expected), Box::new(pair.substituted.unwrap())];
            assert_ne!(pair.labels[0], pair.labels[1]);
            assert_eq!(errors.map(|e| e.to_string()), pair.labels);
        }
        check::<std::num::ParseIntError>();
        check::<std::str::Utf8Error>();
        check::<std::string::FromUtf8Error>();
        check::<std::ffi::NulError>();
        check::<std::net::AddrParseError>();
        check::<std::io::Error>();
        assert!(faults::<()>().is_none());
    }
}

#[test]
fn calendar_callbacks_keep_their_own_return_and_leave_unrelated_calls_alone() {
    let src = "fn main(){ db.write(|w|{ w.put()?; w.done() }); peer.update(|v|{ v.add()?; v.done() }); other.spawn(|v|{ v.skip()?; v.done() }); db.read(|r| Ok(r.get()?)); db.read(|r| Some(r.skip()?)); }";
    for calendar in [false, true] {
        let mut edit = Instrument {
            calendar,
            sites: src
                .match_indices('?')
                .enumerate()
                .map(|(i, (at, _))| (at, i))
                .collect(),
            ..Default::default()
        };
        edit.visit_file(&syn::parse_file(src).unwrap());
        let expected = if calendar {
            BTreeSet::from([0, 1, 3])
        } else {
            BTreeSet::new()
        };
        assert_eq!(edit.bound, expected);
        let out = edit.edits.emit(src);
        assert_eq!(out.matches(".callback(").count(), expected.len());
        assert_eq!(out.matches(".retired(").count(), expected.len());
        syn::parse_file(&out).unwrap();
    }
}
