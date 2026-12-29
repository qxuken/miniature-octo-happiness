//! Route the selected arm to the nearest independent body in one direction.
//! The original scrutinee and patterns still select the arm. Only a
//! failure in the named fixture can detect a wrong result or side effect.
use super::*;
use std::ops::Range;
use syn::{Pat, spanned::Spanned, visit};

fn independent(pat: &Pat, names: &mut BTreeSet<String>) -> bool {
    match pat {
        Pat::Lit(_) | Pat::Wild(_) | Pat::Path(_) | Pat::Range(_) | Pat::Rest(_) => true,
        Pat::Ident(p) => {
            names.insert(syn::ext::IdentExt::unraw(&p.ident).to_string());
            p.subpat
                .as_ref()
                .is_none_or(|(_, pat)| independent(pat, names))
        }
        Pat::TupleStruct(t) => t.elems.iter().all(|p| independent(p, names)),
        Pat::Struct(t) => t.fields.iter().all(|f| independent(&f.pat, names)),
        Pat::Slice(t) => t.elems.iter().all(|p| independent(p, names)),
        Pat::Reference(p) => independent(&p.pat, names),
        Pat::Tuple(t) => t.elems.iter().all(|p| independent(p, names)),
        Pat::Or(o) => o.cases.iter().all(|p| independent(p, names)),
        Pat::Paren(p) => independent(&p.pat, names),
        _ => false,
    }
}

// Ignore ordinary words in an error message, but keep implicit
// formatting captures, including braces written as string escapes.
fn uses_name(tokens: proc_macro2::TokenStream, names: &BTreeSet<String>) -> bool {
    use proc_macro2::TokenTree;
    tokens.into_iter().any(|t| match t {
        TokenTree::Group(g) => uses_name(g.stream(), names),
        TokenTree::Ident(i) => names.contains(&syn::ext::IdentExt::unraw(&i).to_string()),
        TokenTree::Literal(l) => syn::parse_str::<syn::LitStr>(&l.to_string()).is_ok_and(|lit| {
            let raw = lit.value();
            raw.contains('{')
                && raw
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .any(|word| names.contains(word))
        }),
        _ => false,
    })
}
struct Arm {
    body: Range<usize>,
    movable: bool,
    conditional: bool,
}

pub(super) struct Index {
    source: String,
    bodies: BTreeMap<usize, Vec<Arm>>,
    fallbacks: BTreeMap<usize, (Range<usize>, Range<usize>)>,
}

impl<'a> Visit<'a> for Index {
    fn visit_local(&mut self, local: &'a syn::Local) {
        if local.attrs.is_empty()
            && let Some((_, fallback)) = local.init.as_ref().and_then(|i| i.diverge.as_ref())
        {
            let body = fallback.span().byte_range();
            // After a successful binding the pattern names are in scope.
            // Never copy a fallback that could refer to a shadowed name.
            let mut names = BTreeSet::new();
            if independent(&local.pat, &mut names)
                && !uses_name(quote::ToTokens::to_token_stream(fallback), &names)
            {
                self.fallbacks.insert(
                    local.let_token.span.byte_range().start,
                    (local.span().byte_range(), body),
                );
            }
        }
        visit::visit_local(self, local);
    }
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if e.method != "pre_exec" {
            visit::visit_expr_method_call(self, e)
        }
    }
    fn visit_expr_match(&mut self, e: &'a syn::ExprMatch) {
        // Guards stay on their own patterns. Only a copied body must be
        // independent of all bindings, including shadowed outer names.
        let mut names = BTreeSet::new();
        if e.arms.len() >= 2
            && e.arms.iter().all(|a| {
                a.attrs.iter().all(|attr| {
                    matches!(
                        &self.source[attr.span().byte_range()],
                        "#[cfg(any(windows, test))]"
                            | "#[cfg(test)]"
                            | "#[cfg(any(target_os = \"macos\", test))]"
                            | "#[cfg(target_os = \"macos\")]"
                    )
                }) && independent(&a.pat, &mut names)
                    && a.guard.as_ref().is_none_or(|(_, g)| {
                        !self.source[g.span().byte_range()]
                            .split(|c: char| !c.is_alphanumeric() && c != '_')
                            .any(|w| w == "let")
                    })
            })
        {
            let arms: Vec<_> = e
                .arms
                .iter()
                .map(|a| {
                    let body = a.body.span().byte_range();
                    let movable = names.is_empty()
                        || self.source[body.clone()]
                            .split(|c: char| !c.is_alphanumeric() && c != '_')
                            .all(|word| !names.contains(word));
                    Arm {
                        body,
                        movable,
                        conditional: !a.attrs.is_empty(),
                    }
                })
                .collect();
            let start = e.match_token.span.byte_range().start;
            assert!(self.bodies.insert(start, arms).is_none());
        }
        visit::visit_expr_match(self, e)
    }
}

impl Index {
    pub(super) fn parse(source: String) -> Self {
        let tree = syn::parse_file(&source).unwrap();
        let mut index = Self {
            source,
            bodies: BTreeMap::new(),
            fallbacks: BTreeMap::new(),
        };
        index.visit_file(&tree);
        index
    }
    pub(super) fn edit(
        &self,
        site: usize,
        d: &Value,
        edits: &mut Edits,
    ) -> Option<(&'static str, usize)> {
        let start = span(&d["location"]).start;
        if d["kind"] == "let_else" {
            let (statement, fallback) = self.fallbacks.get(&start)?;
            // A real mismatch leaves through the unmodified else. Only a
            // successful binding can activate the original diverging body.
            let body = &self.source[fallback.clone()];
            edits.surround(
                statement.clone(),
                String::new(),
                &format!("if crate::__changes::gate({site},0) {body}"),
            );
            return Some(("gate", 1));
        }
        let arms = self.bodies.get(&start)?;
        // On the macOS test host these matches have all their
        // arms. Only substitute in place, never copy across cfg scopes.
        let conditional = arms.iter().any(|a| a.conditional);
        if conditional
            && !(d["location"]["file"] == "tools/replica-progress-fixture/src/main.rs"
                && d["owner"] == "main")
            && !(cfg!(target_os = "macos")
                && d["location"]["file"] == "xtask/src/maintenance_space.rs"
                && matches!(
                    d["owner"].as_str(),
                    Some("bounded_fill_with_sync" | "replaces_source" | "verify_phase" | "errno")
                ))
        {
            return None;
        }
        if let Some(values) = arm_value::replacements(d) {
            assert_eq!(values.len(), arms.len());
            for (slot, (arm, value)) in arms.iter().zip(values).enumerate() {
                edits.surround(
                    arm.body.clone(),
                    format!(
                        "{{ if crate::__changes::selected({site},{slot}) {{ {value} }} else {{ "
                    ),
                    " } }",
                );
            }
            return Some(("arm-value", arms.len()));
        }
        // Even the first independent arm needs a different destination.
        if conditional || arms.iter().filter(|a| a.movable).count() < 2 {
            return None;
        }
        assert_eq!(d["alternatives"].as_array().unwrap().len(), arms.len());
        for (i, arm) in arms.iter().enumerate() {
            let mut destinations = arms[i + 1..].iter().chain(&arms[..i]).filter(|a| a.movable);
            let replacement = &self.source[destinations.next().unwrap().body.clone()];
            let previous = if arms.len() > 2 {
                let alt = destinations
                    .next_back()
                    .map_or(replacement, |a| &self.source[a.body.clone()]);
                let tag = selector("previous", i);
                format!("if crate::__changes::selected({site},{tag}) {{ {alt} }} else ")
            } else {
                String::new()
            };
            edits.surround(
                arm.body.clone(),
                format!("{{{previous}if crate::__changes::selected({site},{i}) {{ {replacement} }} else {{ "),
                " } }",
            );
        }
        Some(("redirect", arms.len()))
    }
}

#[test]
fn fallback_gate_follows_a_successful_binding_and_skips_shadowed_names() {
    let src = "fn f() { let Some(x) = read() else { return }; consume(x); }";
    let index = Index::parse(src.into());
    let mut edits = Edits::default();
    let start = src.find("let").unwrap();
    let d = json!({"kind":"let_else","location":{"start_byte":start,"end_byte":start+3}});
    assert_eq!(index.edit(7, &d, &mut edits), Some(("gate", 1)));
    let out = edits.emit(src);
    assert!(out.contains("else { return };if crate::__changes::gate(7,0) { return }"));
    assert_eq!(out.matches("read()").count(), 1);
    syn::parse_file(&out).unwrap();
    assert!(
        Index::parse(src.replace("return", "return x"))
            .fallbacks
            .is_empty()
    );
}

#[test]
fn redirected_bodies_wrap_around_without_repeating_the_scrutinee() {
    let src = "fn eval()->i32 { match get() { 1|2 => a(), 3 => b(), _ => c() } }";
    let i = Index::parse(src.into());
    let at = src.find("match").unwrap();
    let d = json!({"location":{"start_byte":at,"end_byte":at+5},"alternatives":["1 | 2","3","_"]});
    let mut edits = Edits::default();
    assert_eq!(i.edit(37, &d, &mut edits), Some(("redirect", 3)));
    let out = edits.emit(src);
    syn::parse_file(&out).unwrap();
    assert_eq!(out.matches("get()").count(), 1);
    for (slot, prev) in [(0, "c"), (1, "a"), (2, "b")] {
        let tag = selector("previous", slot);
        assert!(out.contains(&format!("selected(37,{tag}) {{ {prev}() }} else if")));
    }
    for (slot, next, original) in [(0, "b", "a"), (1, "c", "b"), (2, "a", "c")] {
        assert!(out.contains(&format!(
            "selected(37,{slot}) {{ {next}() }} else {{ {original}()"
        )));
    }
}

#[test]
fn only_independent_destinations_can_replace_a_binding_dependent_body() {
    let src = "fn eval() { match read() { [0] => first(), [x, ..] => use_it(x), [] => empty() } }";
    let at = src.find("match").unwrap();
    let d =
        json!({"location":{"start_byte":at,"end_byte":at+5},"alternatives":["[0]","[x, ..]","[]"]});
    let mut edits = Edits::default();
    assert_eq!(
        Index::parse(src.into()).edit(8, &d, &mut edits),
        Some(("redirect", 3))
    );
    let text = edits.emit(src);
    syn::parse_file(&text).unwrap();
    assert_eq!(text.matches("read()").count(), 1);
    assert_eq!(text.matches("use_it(x)").count(), 1);
    for (slot, next, prev) in [
        (0, "empty", "empty"),
        (1, "empty", "first"),
        (2, "first", "first"),
    ] {
        let tag = selector("previous", slot);
        assert!(text.contains(&format!("selected(8,{tag}) {{ {prev}() }} else if crate::__changes::selected(8,{slot}) {{ {next}()")));
    }
}

#[test]
fn dependent_bodies_shadowed_names_and_conditional_arms_need_separate_fixtures() {
    for arms in [
        "Some(x)=>x,None=>0",
        "whole @ Some(inner)=>inner,None=>0",
        "whole @ Some(inner)=>whole,None=>0",
        "Some((_, x))=>x,None=>0",
        "Some(x) if good(x)=>1,_=>x",
        "_ if let Some(x) = read()=>x,_=>0",
        "Some(x)=>format!(\"{x}\"),_=>empty()",
        "#[cfg(test)] 1=>1,_=>0",
        "(_, y)=>y,_=>1",
        "_=>0",
    ] {
        let i = Index::parse(format!("fn eval(){{match read(){{{arms}}}}}"));
        let at = i.source.find("match").unwrap();
        let d = json!({"kind":"match","location":{"start_byte":at,"end_byte":at+5}});
        assert!(i.edit(4, &d, &mut Edits::default()).is_none());
    }
}

#[test]
fn aliased_ranges_keep_their_binding_on_the_original_arm() {
    let src = "fn f(){match read(){mode @ 0..=1=>edit(mode),2=>copy(),_=>clear()}}";
    let mut edits = Edits::default();
    let at = src.find("match").unwrap();
    let d = json!({"location":{"start_byte":at,"end_byte":at+5},"alternatives":["range","2","_"]});
    assert_eq!(
        Index::parse(src.into()).edit(5, &d, &mut edits),
        Some(("redirect", 3))
    );
    let out = edits.emit(src);
    syn::parse_file(&out).unwrap();
    assert_eq!(out.matches("edit(mode)").count(), 1);
    assert_eq!(out.matches("read()").count(), 1);
}

#[test]
fn guard_only_bindings_do_not_move_or_repeat_the_guard() {
    let src = "fn f(){match read(){Some(x) if ok(x)=>yes(),_=>no()}}";
    let at = src.find("match").unwrap();
    let d = json!({"location":{"start_byte":at,"end_byte":at+5},"alternatives":["Some(x)","_"]});
    let mut edits = Edits::default();
    assert_eq!(
        Index::parse(src.into()).edit(7, &d, &mut edits),
        Some(("redirect", 2))
    );
    let text = edits.emit(src);
    syn::parse_file(&text).unwrap();
    assert_eq!(text.matches("ok(x)").count(), 1);
    assert_eq!(text.matches("read()").count(), 1);
    assert_eq!(text.matches("selected(7,").count(), 2);
}

#[test]
fn ignored_tuple_payloads_can_be_redirected() {
    let i = Index::parse("fn eval() {match read() { Space::Writeback(_) => 1, _ => 0 }}".into());
    assert_eq!(i.bodies.len(), 1);
}

#[test]
fn let_else_only_excludes_names_that_the_fallback_can_read() {
    for (message, admitted) in [
        (r#""missing target""#, true),
        (r#""{target}""#, false),
        (r#""\u{7b}target}""#, false),
        (r#""{other}", other = target"#, false),
    ] {
        let text =
            format!("fn f() {{let [prefix @ .., target] = xs else {{ fail!({message}) }};}}");
        assert_eq!(Index::parse(text).fallbacks.len(), usize::from(admitted));
    }
}

#[test]
fn conditional_arms_keep_their_configuration_and_cannot_be_redirected() {
    let source = r#"fn f(){match self {#[cfg(any(windows, test))] A => false, #[cfg(any(target_os = "macos", test))] B => true}}"#;
    let at = source.find("match").unwrap();
    let mut d = json!({"kind":"match","owner":"replaces_source","alternatives":["A","B"],
        "location":{"file":"xtask/src/maintenance_space.rs","start_byte":at,"end_byte":at+5},
        "conditions":[{"source":"self"}]});
    let index = Index::parse(source.into());
    let mut edits = Edits::default();
    let result = index.edit(3, &d, &mut edits);
    if cfg!(target_os = "macos") {
        assert_eq!(result, Some(("arm-value", 2)));
        let out = edits.emit(source);
        assert!(
            out.contains("#[cfg(any(windows, test))] A => { if crate::__changes::selected(3,0)")
        );
        assert!(out.contains(
            r#"#[cfg(any(target_os = "macos", test))] B => { if crate::__changes::selected(3,1)"#
        ));
    } else {
        assert_eq!(result, None);
    }
    d["conditions"][0]["source"] = json!("other");
    assert_eq!(index.edit(3, &d, &mut Edits::default()), None);
    d["owner"] = json!("elsewhere");
    assert_eq!(index.edit(3, &d, &mut Edits::default()), None);
}

#[test]
fn replacement_preserves_scrutinee_guard_and_local_bindings() {
    let source = "fn begin(){match due.checked_sub(elapsed){Some(delay) if !delay.is_zero()=>sleep(delay),_=>return nanos(elapsed)}}";
    let at = source.find("match").unwrap();
    let mut d = json!({"kind":"match","owner":"begin","alternatives":["Some (delay)","_"],
        "location":{"file":"tools/sqlite-baseline/src/arrivals.rs","start_byte":at,"end_byte":at+5},
        "conditions":[{"source":"due.checked_sub(elapsed)"}]});
    let index = Index::parse(source.into());
    let mut edits = Edits::default();
    assert_eq!(index.edit(3, &d, &mut edits), Some(("arm-value", 2)));
    let out = edits.emit(source);
    syn::parse_file(&out).unwrap();
    for expr in [
        "due.checked_sub(elapsed)",
        "!delay.is_zero()",
        "sleep(delay)",
        "selected(3,0) { return nanos(elapsed) }",
        "selected(3,1) { return 0 }",
    ] {
        assert_eq!(out.matches(expr).count(), 1, "{out}");
    }
    d["owner"] = json!("unrelated");
    assert!(index.edit(3, &d, &mut Edits::default()).is_none());
}
