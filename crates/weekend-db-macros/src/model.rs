use quote::{format_ident, quote};
use syn::{Data, DeriveInput, Expr, Fields, LitInt, LitStr, Path, parse::Parse, spanned::Spanned};

fn nonzero(lit: LitInt) -> syn::Result<u64> {
    let n = lit.base10_parse()?;
    if n == 0 {
        Err(syn::Error::new(
            lit.span(),
            "stable IDs and versions must be nonzero",
        ))
    } else {
        Ok(n)
    }
}
pub(crate) fn expand(input: DeriveInput) -> syn::Result<proc_macro2::TokenStream> {
    if !input.generics.params.is_empty() || input.generics.where_clause.is_some() {
        return Err(syn::Error::new(
            input.generics.span(),
            "Model requires an owned, nongeneric struct",
        ));
    }
    let mut type_id = None;
    let mut version = None;
    let mut retired = Vec::new();
    let mut path: Path = syn::parse_quote!(::weekend_db_typed);
    let mut crate_seen = false;
    for attr in &input.attrs {
        if attr.path().is_ident("weekend") {
            attr.parse_nested_meta(|meta| {
                if meta.path.is_ident("type_id") {
                    if type_id.is_some() {
                        return Err(meta.error("duplicate type_id"));
                    }
                    type_id = Some(nonzero(meta.value()?.parse()?)?);
                } else if meta.path.is_ident("version") {
                    if version.is_some() {
                        return Err(meta.error("duplicate version"));
                    }
                    version = Some(nonzero(meta.value()?.parse()?)?);
                } else if meta.path.is_ident("reserved") {
                    let content;
                    syn::parenthesized!(content in meta.input);
                    for lit in content.parse_terminated(LitInt::parse, syn::Token![,])? {
                        let id = nonzero(lit)?;
                        if retired.contains(&id) {
                            return Err(meta.error("duplicate reserved field ID"));
                        }
                        retired.push(id);
                    }
                } else if meta.path.is_ident("crate") {
                    if crate_seen {
                        return Err(meta.error("duplicate crate path"));
                    }
                    crate_seen = true;
                    path = meta.value()?.parse::<LitStr>()?.parse()?;
                } else {
                    return Err(meta.error("expected type_id, version, reserved(...), or crate"));
                }
                Ok(())
            })?;
        }
    }
    let type_id = type_id.ok_or_else(|| {
        syn::Error::new(
            input.ident.span(),
            "add #[weekend(type_id = ..., version = ...)]",
        )
    })?;
    let version = version
        .ok_or_else(|| syn::Error::new(input.ident.span(), "missing explicit schema version"))?;
    let fields = match input.data {
        Data::Struct(s) => match s.fields {
            Fields::Named(f) => f.named,
            _ => {
                return Err(syn::Error::new(
                    s.fields.span(),
                    "Model requires named fields",
                ));
            }
        },
        _ => {
            return Err(syn::Error::new(
                input.ident.span(),
                "Model supports structs only",
            ));
        }
    };
    struct Field<'a> {
        id: u64,
        label: String,
        ident: &'a syn::Ident,
        ty: &'a syn::Type,
        unique: bool,
        default: Option<Expr>,
        constant: syn::Ident,
    }
    let mut model: Vec<Field<'_>> = Vec::new();
    for field in &fields {
        let ident = field
            .ident
            .as_ref()
            .ok_or_else(|| syn::Error::new(field.span(), "expected named field"))?;
        let ty = &field.ty;
        let mut id = None;
        let mut unique = false;
        let mut default: Option<Expr> = None;
        let mut label = ident.to_string().trim_start_matches("r#").to_string();
        let mut label_seen = false;
        for attr in &field.attrs {
            if attr.path().is_ident("weekend") {
                attr.parse_nested_meta(|meta| {
                    if meta.path.is_ident("id") {
                        if id.is_some() {
                            return Err(meta.error("duplicate field ID"));
                        }
                        id = Some(nonzero(meta.value()?.parse()?)?);
                    } else if meta.path.is_ident("unique") {
                        if unique {
                            return Err(meta.error("duplicate unique"));
                        }
                        unique = true;
                    } else if meta.path.is_ident("default") {
                        if default.is_some() {
                            return Err(meta.error("duplicate default"));
                        }
                        default = Some(if meta.input.peek(syn::Token![=]) {
                            meta.value()?.parse()?
                        } else {
                            syn::parse_quote!(::core::default::Default::default())
                        });
                    } else if meta.path.is_ident("name") {
                        if label_seen {
                            return Err(meta.error("duplicate name"));
                        }
                        label_seen = true;
                        label = meta.value()?.parse::<LitStr>()?.value();
                        if label.is_empty() {
                            return Err(meta.error("field name cannot be empty"));
                        }
                    } else {
                        return Err(meta.error("expected id, unique, default, or name"));
                    }
                    Ok(())
                })?;
            }
        }
        let id = id.ok_or_else(|| {
            syn::Error::new(ident.span(), "each field needs #[weekend(id = ...)]")
        })?;
        if model.iter().any(|f| f.id == id) || retired.contains(&id) {
            return Err(syn::Error::new(
                ident.span(),
                "field ID duplicates an active or reserved ID",
            ));
        }
        if model.iter().any(|f| f.label == label) {
            return Err(syn::Error::new(ident.span(), "duplicate stored field name"));
        }
        let constant = format_ident!(
            "{}",
            ident.to_string().trim_start_matches("r#").to_uppercase()
        );
        if model.iter().any(|f| f.constant == constant) {
            return Err(syn::Error::new(
                ident.span(),
                "generated field constant names collide",
            ));
        }
        model.push(Field {
            id,
            label,
            ident,
            ty,
            unique,
            default,
            constant,
        });
    }
    let name = input.ident;
    let constants = model.iter().map(
        |Field {
             unique,
             constant,
             ty,
             id,
             ..
         }| {
            if *unique {
                quote!(pub const #constant: #path::Index<Self,#ty> = #path::Index::new(#id);)
            } else {
                quote!(pub const #constant: u64 = #id;)
            }
        },
    );
    let uniques = model.iter().filter(|f| f.unique).map(|f| f.id);
    let checks = model.iter().map(|Field { unique, ty, .. }| {
        let check = unique.then(|| quote!(#path::__private::unique::<#ty>();));
        quote!(#check <#ty as #path::FieldValue>::validate_type()?;)
    });
    let specs = model.iter().map(|Field{id,ty,label,default,..}| {
        let value = default.as_ref().map(|expr| quote!(<#ty as #path::FieldValue>::encode_field(&(#expr), db)?))
            .unwrap_or_else(|| quote!(::core::option::Option::None));
        quote!(#path::engine::schema::FieldSpec {id:#id,name:#label,kind:<#ty as #path::FieldValue>::KIND,required:!<#ty as #path::FieldValue>::OPTIONAL,nullable:<#ty as #path::FieldValue>::NULLABLE,default:#value})
    });
    let decodes = model.iter().map(|Field{ident,ty,id,default,..}| {
        let read = default.as_ref().map(|expr| quote!(::core::option::Option::Some(|| -> #ty {#expr})))
            .unwrap_or_else(|| quote!(::core::option::Option::None));
        quote!(#ident: #path::__private::read::<#ty>(record, schema, #id, <Self as #path::Model>::VERSION, #read)?)
    });
    let patches = model.iter().map(
        |Field { id, ident, .. }| quote!(raw = #path::__private::set(db, raw, #id, &self.#ident)?;),
    );
    Ok(quote! {
        impl #name {#(#constants)*}
        impl #path::Model for #name {
            const TYPE_ID:u64=#type_id;
            const VERSION:u64=#version;
            const UNIQUE_FIELDS:&'static [u64]=&[#(#uniques),*];
            fn schema(db: &#path::engine::Database) -> #path::Result<#path::Schema> {
                #(#checks)*
                ::core::result::Result::Ok(#path::Schema::build(db,<Self as #path::Model>::TYPE_ID,<Self as #path::Model>::VERSION,&[#(#specs),*],&[#(#retired),*])?)
            }
            fn decode(record: &#path::Record, schema: &#path::Schema) -> #path::Result<Self> {
                #path::__private::validate(record,schema,<Self as #path::Model>::TYPE_ID)?;
                ::core::result::Result::Ok(Self {#(#decodes),*})
            }
            fn patch(&self,db:&#path::engine::Database,record:&#path::Record) -> #path::Result<#path::Record> {
                if record.type_id()!=<Self as #path::Model>::TYPE_ID {return ::core::result::Result::Err(#path::Error::TypeMismatch);}
                let mut raw=::core::clone::Clone::clone(record);
                #(#patches)*
                #(raw=raw.remove(#retired)?;)*
                ::core::result::Result::Ok(raw)
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_ambiguous_model_definitions_with_useful_diagnostics() {
        for (source, expected) in [
            ("struct A { a: String }", "type_id"),
            (
                "#[weekend(type_id=1,version=0)] struct A { #[weekend(id=1)] a: String }",
                "nonzero",
            ),
            (
                "#[weekend(type_id=1,version=1)] struct A { a: String }",
                "each field",
            ),
            (
                "#[weekend(type_id=1,version=1)] struct A { #[weekend(id=1)] a:String, #[weekend(id=1)] b:bool }",
                "duplicates",
            ),
            (
                "#[weekend(type_id=1,version=1,reserved(1))] struct A { #[weekend(id=1)] a:String }",
                "reserved",
            ),
            (
                "#[weekend(type_id=1,version=1)] struct A<T> { #[weekend(id=1)] a:T }",
                "nongeneric",
            ),
            (
                "#[weekend(type_id=1,version=1)] struct A(String);",
                "named fields",
            ),
            (
                "#[weekend(type_id=1,version=1)] struct A { #[weekend(id=1,uniqe)] a:String }",
                "expected id",
            ),
        ] {
            let error = expand(syn::parse_str(source).unwrap()).expect_err("expected diagnostic");
            assert!(error.to_string().contains(expected), "{error}");
        }
    }
}

#[cfg(test)]
mod decision_tests {
    use super::*;
    #[test]
    fn metadata_and_field_options_have_rejected_and_valid_controls() {
        for (source, message) in [
            ("#[weekend(version=1)] struct A {}", "type_id"),
            ("#[weekend(type_id=1)] struct A {}", "version"),
            ("#[weekend(type_id=)] struct A {}", "unexpected end"),
            (
                "#[weekend(type_id=1,version=1)] struct A where u64: Copy {}",
                "nongeneric",
            ),
            (
                "#[weekend(type_id=1,version=1)] enum A { A }",
                "structs only",
            ),
            ("#[weekend(type_id=1,version=1)] struct A;", "named fields"),
            (
                "#[weekend(type_id=18446744073709551616,version=1)] struct A {}",
                "too large",
            ),
        ] {
            let error = expand(syn::parse_str(source).unwrap()).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
        }
        for (options, message) in [
            ("type_id=2", "duplicate type_id"),
            ("version=2", "duplicate version"),
            ("reserved(2,2)", "duplicate reserved"),
            ("reserved(0)", "nonzero"),
            ("crate=\"x\",crate=\"y\"", "duplicate crate"),
            ("crate=\"not a path!\"", "unexpected token"),
            ("unknown", "expected type_id"),
        ] {
            let source = format!("#[weekend(type_id=1,version=1,{options})] struct A {{}}");
            let error = expand(syn::parse_str(&source).unwrap()).unwrap_err();
            assert!(error.to_string().contains(message), "{options}: {error}");
        }
        for (options, message) in [
            ("id=1", "duplicate field ID"),
            ("unique,unique", "duplicate unique"),
            ("default,default=3", "duplicate default"),
            ("name=\"a\",name=\"b\"", "duplicate name"),
            ("name=\"\"", "cannot be empty"),
            ("wat", "expected id"),
        ] {
            let source = format!(
                "#[weekend(type_id=1,version=1)] struct A {{ #[weekend(id=1,{options})] a:u64 }}"
            );
            let error = expand(syn::parse_str(&source).unwrap()).unwrap_err();
            assert!(error.to_string().contains(message), "{options}: {error}");
        }
        for (fields, message) in [
            (
                "#[weekend(id=1,name=\"same\")] a:u64, #[weekend(id=2,name=\"same\")] b:u64",
                "stored field name",
            ),
            (
                "#[weekend(id=1)] a:u64, #[weekend(id=2)] A:u64",
                "constant names collide",
            ),
        ] {
            let source = format!("#[weekend(type_id=1,version=1)] struct A {{ {fields} }}");
            assert!(
                expand(syn::parse_str(&source).unwrap())
                    .unwrap_err()
                    .to_string()
                    .contains(message)
            );
        }
        for source in [
            "#[allow(dead_code)] #[weekend(type_id=1,version=1,reserved())] struct A {}",
            "#[weekend(type_id=1,version=2,reserved(9),crate=\"crate::typed\")] struct A { #[allow(dead_code)] #[weekend(id=1,unique,name=\"kind\")] r#type:String, #[weekend(id=2,default)] value:u64, #[weekend(id=3,default=7)] count:u64 }",
        ] {
            syn::parse2::<syn::File>(expand(syn::parse_str(source).unwrap()).unwrap()).unwrap();
        }
    }
}
