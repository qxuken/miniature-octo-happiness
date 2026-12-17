//! Route a selected arm to the next arm's uninstrumented body once.
//! The original scrutinee and patterns still select the arm. Only a
//! failure in the named fixture can detect a wrong result or side effect.
use super::*;
use std::ops::Range;
use syn::{Pat, spanned::Spanned, visit};

fn independent(pat: &Pat) -> bool {
    match pat {
        Pat::Lit(_) | Pat::Wild(_) | Pat::Path(_) | Pat::Range(_) => true,
        Pat::TupleStruct(t) => t.elems.iter().all(independent),
        Pat::Tuple(t) => t.elems.iter().all(independent),
        Pat::Or(o) => o.cases.iter().all(independent),
        Pat::Paren(p) => independent(&p.pat),
        _ => false,
    }
}

pub(super) struct Index {
    source: String,
    bodies: BTreeMap<usize, Vec<Range<usize>>>,
}

impl<'a> Visit<'a> for Index {
    fn visit_expr_method_call(&mut self, e: &'a syn::ExprMethodCall) {
        if e.method != "pre_exec" {
            visit::visit_expr_method_call(self, e)
        }
    }
    fn visit_expr_match(&mut self, e: &'a syn::ExprMatch) {
        if e.arms.len() >= 2
            && e.arms
                .iter()
                .all(|a| a.attrs.is_empty() && a.guard.is_none() && independent(&a.pat))
        {
            let start = e.match_token.span.byte_range().start;
            let ranges = e.arms.iter().map(|a| a.body.span().byte_range()).collect();
            assert!(self.bodies.insert(start, ranges).is_none());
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
        let arms = self.bodies.get(&span(&d["location"]).start)?;
        assert_eq!(d["alternatives"].as_array().unwrap().len(), arms.len());
        for (i, body) in arms.iter().enumerate() {
            let replacement = &self.source[arms[(i + 1) % arms.len()].clone()];
            edits.surround(
                body.clone(),
                format!("{{if crate::__changes::selected({site},{i}) {{ {replacement} }} else {{ "),
                " } }",
            );
        }
        Some(("redirect", arms.len()))
    }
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
    for (slot, next, original) in [(0, "b", "a"), (1, "c", "b"), (2, "a", "c")] {
        assert!(out.contains(&format!(
            "selected(37,{slot}) {{ {next}() }} else {{ {original}()"
        )));
    }
}

#[test]
fn guards_bindings_and_conditional_arms_need_separate_fixtures() {
    for arms in [
        "Some(x)=>x,None=>0",
        "Some((_, x))=>x,None=>0",
        "1 if ok()=>1,_=>0",
        "#[cfg(test)] 1=>1,_=>0",
        "(_, y)=>y,_=>1",
        "_=>0",
    ] {
        let i = Index::parse(format!("fn eval(){{match read(){{{arms}}}}}"));
        assert!(i.bodies.is_empty());
    }
}

#[test]
fn ignored_tuple_payloads_can_be_redirected() {
    let i = Index::parse("fn eval() {match read() { Space::Writeback(_) => 1, _ => 0 }}".into());
    assert_eq!(i.bodies.len(), 1);
}
