#[cfg(test)]
mod tests_local {
    use super::*;

    #[test]
    fn resolution_keeps_field_order_and_renamed_crate() {
        let expanded = resolution::expand(syn::parse_quote! {
            #[derive(Clone)]
            #[resolution(crate = "app_db")]
            struct Choice {
                #[resolve] first: Goal,
                skipped: String,
                #[doc = "latest"] #[resolve] second: Goal,
            }
        });
        assert!(expanded.is_ok());
        let text = expanded.unwrap().to_string().replace(' ', "");
        assert!(text.contains("app_db::crdt::ResolutionforChoice"));
        let prefix = "app_db::crdt::Resolution::resolve_fields(&mutself.";
        assert_eq!(text.matches(prefix).count(), 2);
        assert!(text.contains(&format!("{prefix}first,actor)?;{prefix}second,actor)?;")));
        assert!(!text.contains("skipped"));
    }

    #[test]
    fn duplicate_selection_is_distinct_from_missing_selection() {
        for (field, expected) in [
            ("#[resolve] #[resolve] x:Goal", "duplicate #[resolve]"),
            ("#[doc = \"field\"] x:Goal", "mark a field with #[resolve]"),
        ] {
            let input = syn::parse_str(&format!("struct Choice {{ {field} }}")).unwrap();
            assert_eq!(
                resolution::expand(input)
                    .err()
                    .map(|e| e.to_string())
                    .as_deref(),
                Some(expected)
            );
        }
    }

    #[test]
    fn model_constants_distinguish_an_index_from_a_field_id() {
        let expanded = model::expand(syn::parse_quote! {
            #[weekend(type_id = 7)]
            #[weekend(version = 2)]
            struct Item {
                #[weekend(id = 1)]
                #[weekend(unique)]
                slug: String,
                #[weekend(id = 2, default = 41)]
                count: u64,
            }
        });
        assert!(expanded.is_ok());
        let text = expanded.unwrap().to_string().replace(' ', "");
        assert!(text.contains("constSLUG:::weekend_db_typed::Index<Self,String>"));
        assert!(text.contains("constCOUNT:u64=2"));
        assert!(text.contains("Some(||->u64{41})"));
    }

    #[test]
    fn repeated_field_properties_reject_the_second_attribute() {
        for (property, expected) in [
            ("default", "duplicate default"),
            ("id = 4", "duplicate field ID"),
            ("unique", "duplicate unique"),
            ("name = \"x\"", "duplicate name"),
        ] {
            let source = format!(
                "#[weekend(type_id=1,version=1)] struct I {{ #[weekend({property})] #[weekend({property})] x:u64 }}"
            );
            let error = model::expand(syn::parse_str(&source).unwrap()).err();
            assert_eq!(error.map(|e| e.to_string()).as_deref(), Some(expected));
        }
    }
    #[test]
    fn both_resolve_annotations_survive_in_the_generated_trait() {
        let expanded = resolution::expand(syn::parse_quote! {
            struct Choice {
                #[resolve] name: Text,
                #[resolve] price: Money,
            }
        });
        assert!(expanded.is_ok());
        let text = expanded.unwrap().to_string().replace(' ', "");
        assert_eq!(text.matches("resolve_fields(&mutself.").count(), 2);
        assert!(text.contains("resolve_fields(&mutself.name,actor)"));
        assert!(text.contains("resolve_fields(&mutself.price,actor)"));
    }

    #[test]
    fn reserved_ids_are_retired_in_the_schema_and_removed_when_patching() {
        let expanded = model::expand(syn::parse_quote! {
            #[weekend(type_id = 7, version = 3, reserved(8,11))]
            struct Item { #[weekend(id=1)] title: String }
        });
        assert!(expanded.is_ok());
        let text = expanded.unwrap().to_string().replace(' ', "");
        assert!(text.contains("&[8u64,11u64]"));
        assert!(text.contains("raw=raw.remove(8u64)?;raw=raw.remove(11u64)?;"));
    }
}

// Count successful syntax checks, including compile_error! diagnostics.
// Keep the original parser and propagate its exact return value.
mod sxt {
    use std::cell::Cell;
    thread_local! {static PARSED:Cell<usize>=const{Cell::new(0)};}
    pub(super) fn parse2<T: syn::parse::Parse>(tokens: proc_macro2::TokenStream) -> syn::Result<T> {
        let parsed = syn::parse2(tokens)?;
        PARSED.set(PARSED.get() + 1);
        Ok(parsed)
    }
    #[test]
    fn valid_sources_and_bounds_determine_the_number_of_expansions() {
        for (input, count) in [
            (b"struct A;".as_slice(), 6),
            (b"enum E { A, B }", 6),
            (b"not valid Rust", 3),
            (&[b' '; 8192], 3),
            (&[b' '; 8193], 0),
        ] {
            PARSED.set(0);
            super::derive_tokens(input);
            assert_eq!(PARSED.get(), count);
        }
    }
}
