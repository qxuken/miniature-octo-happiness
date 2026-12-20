//! A custom message replaces Rust's default "assertion failed" diagnostic.
//! Preserve the assertion, its evaluation order and its formatting arguments.
//! Only prefix the message in disposable copies of selected unit tests.
use super::Edits;
use std::collections::BTreeSet;
use syn::{Ident, ItemFn, UseTree, ext::IdentExt, parse::ParseStream, visit::Visit};

// The reviewed fixtures commonly use super::* to import their own module.
// Check the entire file, including parent modules, before editing a test.
// Skip ambiguous imports rather than trying to resolve external macros.
#[derive(Default)]
struct Shadow(bool);

impl<'a> Visit<'a> for Shadow {
    fn visit_item_macro(&mut self, m: &'a syn::ItemMacro) {
        self.0 |= m.ident.as_ref().is_some_and(is_assert);
    }
    fn visit_item_use(&mut self, u: &'a syn::ItemUse) {
        if matches!(&u.tree, UseTree::Path(p) if p.ident == "super" && matches!(&*p.tree, UseTree::Glob(_)))
        {
            return;
        }
        syn::visit::visit_item_use(self, u);
    }
    fn visit_use_tree(&mut self, tree: &'a UseTree) {
        self.0 |= match tree {
            UseTree::Name(n) => is_assert(&n.ident),
            UseTree::Rename(n) => is_assert(&n.rename),
            UseTree::Glob(_) => true,
            _ => false,
        };
        syn::visit::visit_use_tree(self, tree);
    }
    fn visit_attribute(&mut self, a: &'a syn::Attribute) {
        self.0 |= a.path().is_ident("macro_use");
    }
}

fn is_assert(ident: &Ident) -> bool {
    ident.unraw() == "assert"
}

fn message(input: ParseStream<'_>) -> syn::Result<syn::LitStr> {
    input.parse::<syn::Expr>()?;
    input.parse::<syn::Token![,]>()?;
    let literal = input.parse()?;
    if !input.is_empty() {
        input.parse::<syn::Token![,]>()?;
        input.parse::<proc_macro2::TokenStream>()?;
    }
    Ok(literal)
}

struct Messages<'a>(&'a mut Edits);

impl<'a> Visit<'a> for Messages<'_> {
    // Leave nested helpers and closures (including caught panics) alone.
    fn visit_item(&mut self, _: &'a syn::Item) {}
    fn visit_expr_closure(&mut self, _: &'a syn::ExprClosure) {}
    fn visit_macro(&mut self, m: &'a syn::Macro) {
        if m.path.is_ident("assert")
            && let Ok(lit) = m.parse_body_with(message)
            && let Some(text) = lit.span().source_text()
            && let Some(quote) = text.find('"')
            && !lit.value().starts_with("assertion ")
        {
            // Insert inside the original delimiters. Re-quoting would lose
            // raw string syntax, escapes or implicit format captures.
            let start = lit.span().byte_range().start + quote + 1;
            self.0
                .surround(start..start, "assertion failed: ".into(), "");
        }
    }
}

struct Selected<'a>(&'a BTreeSet<String>, &'a mut Edits);

impl<'a> Visit<'a> for Selected<'_> {
    fn visit_item_fn(&mut self, f: &'a ItemFn) {
        let has = |name: &str| f.attrs.iter().any(|a| a.path().is_ident(name));
        if has("test")
            && !has("ignore")
            && !has("should_panic")
            && self.0.contains(&f.sig.ident.to_string())
        {
            Messages(self.1).visit_block(&f.block);
        }
    }
}

pub(super) fn mark(file: &syn::File, tests: &BTreeSet<String>, edits: &mut Edits) {
    let mut shadow = Shadow::default();
    shadow.visit_file(file);
    if !shadow.0 {
        Selected(tests, edits).visit_file(file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[test]
    fn windows_transcript_keeps_the_pinned_path_assertion_unambiguous() {
        let src = include_str!("../../../../xtask/src/windows_trace.rs");
        let copy = super::super::super::fixture_source(
            "xtask/src/windows_trace.rs",
            src,
            &serde_json::Value::Null,
        );
        let mut edits = Edits::default();
        mark(
            &syn::parse_file(&copy).unwrap(),
            &BTreeSet::from(["windows_path_escapes_devices_and_aliases_reject".into()]),
            &mut edits,
        );
        let output = edits.emit(&copy);
        assert!(
            output.contains(r#"assert!(relative_name(path).is_err(), "assertion failed: {path}")"#)
        );
    }

    fn edited(src: &str) -> String {
        let mut edits = Edits::default();
        mark(
            &syn::parse_file(src).unwrap(),
            &BTreeSet::from(["selected".into()]),
            &mut edits,
        );
        edits.emit(src)
    }

    #[test]
    fn marks_only_literal_messages_without_reprinting_the_condition_or_arguments() {
        let src = r###"
            mod tests {
                use super::*;
                #[test] fn selected() {
                    assert!(check::<A, B>(), "α {name:?} {{}} {}", next());
                    assert!(matches!(v, (a, b)), r##"quote " {a} \x"##,);
                    assert!(false, "line\n{b}")
                }
            }
        "###;
        let expected = src
            .replace("α ", "assertion failed: α ")
            .replace("quote ", "assertion failed: quote ")
            .replace("line", "assertion failed: line");
        assert_eq!(edited(src), expected);
        assert_eq!(edited(&expected), expected);
    }

    #[test]
    fn unrelated_panics_indirect_formats_and_unselected_tests_keep_their_diagnostics() {
        let src = r#"
            #[test] fn selected() {
                assert!(true,);
                assert!(true, concat!("a", "b"));
                panic!("failure");
                std::assert!(true, "qualified");
                assert_eq!(a, b, "equality");
                fn inner() { assert!(true, "helper"); }
                catch_unwind(|| assert!(false, "caught"));
            }
            #[test] fn other() { assert!(true, "other"); }
        "#;
        assert_eq!(edited(src), src);
        for attr in ["", "#[test] #[ignore]", "#[test] #[should_panic]"] {
            let item = format!(r#"{attr} fn selected() {{ assert!(true, "skip"); }}"#);
            assert_eq!(edited(&item), item);
        }
    }

    #[test]
    fn ambiguous_assert_names_disable_prefixing() {
        for declaration in [
            "macro_rules! assert { () => {} }",
            "use other::{one, assert};",
            "use other::check as r#assert;",
            "use other::*;",
            "#[macro_use] extern crate other;",
        ] {
            let item = format!(
                r#"{declaration} mod tests {{ #[test] fn selected() {{ assert!(false, "leave"); }} }}"#
            );
            assert_eq!(edited(&item), item);
        }
    }
}
