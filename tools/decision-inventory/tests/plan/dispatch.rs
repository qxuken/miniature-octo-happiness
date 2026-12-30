//! Exercise the routing decisions with inert payloads. Preserve the source
//! patterns and capture the full destination expression, including arguments.
//! Invoking a controller here would turn a routing test into a real operation.
use proc_macro2::TokenStream;
use quote::{ToTokens, format_ident, quote};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use syn::{Expr, ExprMatch, Item, Pat, Stmt, parse::Parser};

const TABLE: &str = include_str!("dispatch.tsv");
const TASK: &str = include_str!("../../../../xtask/src/main.rs");
const COMMAND: &str = include_str!("../../../../xtask/src/r1_plan/qualify.rs");

fn dispatch(file: &syn::File, task: bool) -> &ExprMatch {
    let bodies = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(f) if task && f.sig.ident == "execute" && mask(&f.attrs, true) == "LMW" => {
                Some(&*f.block)
            }
            Item::Impl(i)
                if !task
                    && i.self_ty.to_token_stream().to_string() == "Command"
                    && mask(&i.attrs, true) == "LMW" =>
            {
                i.items.iter().find_map(|m| match m {
                    syn::ImplItem::Fn(f)
                        if f.sig.ident == "run" && mask(&f.attrs, true) == "LMW" =>
                    {
                        Some(&f.block)
                    }
                    _ => None,
                })
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [body] = bodies.as_slice() else {
        panic!("ambiguous controller")
    };
    let Some(Stmt::Expr(Expr::Match(expr), None)) = body.stmts.last() else {
        panic!("expected tail dispatch")
    };
    assert_eq!(
        expr.expr.to_token_stream().to_string(),
        if task { "cli . task" } else { "self" }
    );
    if task {
        let prefix = &body.stmts[..body.stmts.len() - 1];
        assert_eq!(quote!(#(#prefix)*).to_string(),quote!(
            #[cfg(target_os="linux")]
            if let Task::QuotaGuest(options)=cli.task { return quota_guest::run(options); }
            let root = dunce::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap())?;
            let mut run = Run::new(root.clone());
        ).to_string());
    } else {
        assert_eq!(body.stmts.len(), 1);
    }
    expr
}

fn mask(attrs: &[syn::Attribute], task: bool) -> &'static str {
    assert!(!attrs.iter().any(|a| a.path().is_ident("cfg_attr")));
    let gates = attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .collect::<Vec<_>>();
    match gates.as_slice() {
        [] if !task => "LM",
        [] => "LMW",
        [a] => match a.meta.to_token_stream().to_string().as_str() {
            "cfg (unix)" => "LM",
            "cfg (windows)" => "W",
            "cfg (target_os = \"macos\")" => "M",
            "cfg (target_os = \"linux\")" => "L",
            "cfg (any (unix , windows))"
            | "cfg (any (target_os = \"linux\" , target_os = \"macos\" , windows))"
            | "cfg (any (target_os = \"macos\" , target_os = \"linux\" , windows))" => "LMW",
            other => panic!("unreviewed gate {other}"),
        },
        _ => panic!("multiple gates"),
    }
}

// Instantiate a unit-valued enum from the independent table, without
// manufacturing values of real path, credential or process option types.
fn instance(pattern: &Pat) -> TokenStream {
    match pattern {
        Pat::TupleStruct(p) if p.elems.len() == 1 => {
            let v = &p.path.segments.last().unwrap().ident;
            quote!(#v(()))
        }
        Pat::Struct(p) if p.rest.is_none() => {
            let v = &p.path.segments.last().unwrap().ident;
            let fields = p.fields.iter().map(|f| &f.member);
            quote!(#v { #(#fields: ()),* })
        }
        Pat::Path(p) => p.path.segments.last().unwrap().ident.to_token_stream(),
        _ => panic!("unreviewed dispatch pattern"),
    }
}

fn program(task: bool, os: char, file: &syn::File) -> (TokenStream, usize) {
    let which = if task { "Task" } else { "Command" };
    let ty = format_ident!("{which}");
    let module = format_ident!("{}_{}", which.to_lowercase(), os.to_ascii_lowercase());
    let expected = TABLE
        .lines()
        .skip(1)
        .filter_map(|line| {
            let mut cols = line.split('\t');
            let [name, platforms, pat, body] = std::array::from_fn(|_| cols.next().unwrap());
            assert!(cols.next().is_none());
            assert!(matches!(name, "Task" | "Command"));
            assert!(matches!(platforms, "L" | "M" | "W" | "LM" | "LMW"));
            if name == "Command" {
                assert_eq!(platforms, "LM");
            }
            (name == which && platforms.contains(os)).then(|| {
                let pat = Pat::parse_single.parse_str(pat).unwrap();
                let expr = syn::parse_str::<Expr>(body).unwrap();
                (
                    instance(&pat),
                    pat.to_token_stream().to_string(),
                    expr.into_token_stream().to_string(),
                )
            })
        })
        .collect::<Vec<_>>();
    let actual = dispatch(file, task);
    let declaration = file
        .items
        .iter()
        .find_map(|i| match i {
            Item::Enum(e) if e.ident == ty && mask(&e.attrs, true) == "LMW" => Some(e),
            _ => None,
        })
        .unwrap();
    let mut declared = declaration
        .variants
        .iter()
        .filter(|v| mask(&v.attrs, task).contains(os))
        .map(|v| v.ident.to_string())
        .collect::<BTreeSet<_>>();
    let arms = actual
        .arms
        .iter()
        .filter(|a| mask(&a.attrs, task).contains(os))
        .collect::<Vec<_>>();
    let count = expected.len();
    assert_eq!(arms.len(), count);
    let mut names = BTreeSet::new();
    let mut variants = vec![];
    let mut routes = vec![];
    let mut checks = vec![];
    for (n, ((entry, pattern, body), arm)) in expected.iter().zip(&arms).enumerate() {
        let pat = &arm.pat;
        assert!(arm.guard.is_none());
        assert_eq!(pat.to_token_stream().to_string(), *pattern);
        let variant = entry.clone().into_iter().next().unwrap().to_string();
        assert!(declared.remove(&variant), "missing {variant} on {os}");
        assert!(names.insert(pattern));
        let destination = arm.body.to_token_stream().to_string();
        let wrong = arms
            .iter()
            .cycle()
            .skip(n + 1)
            .take(count)
            .map(|other| other.body.to_token_stream().to_string())
            .find(|v| v != body)
            .unwrap();
        variants.push(entry);
        routes.push(quote!(#pat => if redirect==Some(#n) {#wrong} else {#destination}));
        checks.push(quote!(if (#ty::#entry).route(redirect) != #body { failed.push(#n); }));
    }
    let receiver = if task {
        quote!(let cli=Cli{task:self};)
    } else {
        quote!()
    };
    assert!(declared.is_empty(), "{declared:?}");
    let scrutinee = &actual.expr;
    let cli = task.then(|| {
        quote!(
            struct Cli {
                task: Task,
            }
        )
    });
    (
        quote! {
            mod #module {
                #cli
                enum #ty { #(#variants),* }
                impl #ty {
                    fn route(self,redirect:Option<usize>)->&'static str {
                        #receiver
                        match #scrutinee { #(#routes),* }
                    }
                }
                fn failures(redirect:Option<usize>)->Vec<usize> {
                    let mut failed=vec![];
                    #(#checks)*
                    failed
                }
                #[test]
                fn every_route() {
                    assert!(failures(None).is_empty());
                    for i in 0..#count { assert_eq!(failures(Some(i)),[i]); }
                }
            }
        },
        count,
    )
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn replay_dispatch_tables() {
    assert_eq!(TABLE.lines().next(), Some("enum\tplatforms\tpattern\tbody"));
    let task = syn::parse_file(TASK).unwrap();
    let command = syn::parse_file(COMMAND).unwrap();
    assert!(task.items.iter().any(|i|matches!(i,Item::Mod(m) if m.ident=="r1_plan" && m.content.is_none() && mask(&m.attrs,true)=="LM")));
    assert_eq!(dispatch(&task, true).arms.len(), 62);
    assert_eq!(dispatch(&command, false).arms.len(), 15);
    assert_eq!(TABLE.lines().count(), 78);
    let mut src = quote!(#![allow(unused_variables)]);
    for (file, is_task, os, count) in [
        (&task, true, 'L', 54),
        (&task, true, 'M', 53),
        (&task, true, 'W', 25),
        (&command, false, 'L', 15),
        (&command, false, 'M', 15),
    ] {
        let (module, n) = program(is_task, os, file);
        assert_eq!(n, count);
        src.extend(module);
    }
    let dir = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("wdb-route-check-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let scratch = Scratch(dir);
    let path = scratch.0.join("routes.rs");
    fs::write(&path, src.to_string()).unwrap();
    let binary = scratch
        .0
        .join(format!("routes{}", std::env::consts::EXE_SUFFIX));
    let opt = if cfg!(debug_assertions) {
        "opt-level=0"
    } else {
        "opt-level=3"
    };
    let compile = Command::new("rustc")
        .args(["--edition=2024", "--test", "-C", opt])
        .arg(&path)
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compile.status.success(),
        "{}",
        String::from_utf8_lossy(&compile.stderr)
            .chars()
            .take(800)
            .collect::<String>()
    );
    let result = Command::new(binary).output().unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stdout)
    );
    assert!(String::from_utf8_lossy(&result.stdout).contains("5 passed; 0 failed; 0 ignored"));
}

pub(super) fn check_bindings(inv: &serde_json::Value, review: &serde_json::Value) {
    const LEDGER: &str = "docs/decisions/tooling-dispatch.md";
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in [
        LEDGER,
        "tools/decision-inventory/tests/plan/dispatch.tsv",
        "tools/decision-inventory/tests/plan/dispatch.rs",
    ] {
        assert_eq!(
            review["reference_files"][file],
            super::hash(&fs::read(root.join(file)).unwrap())
        );
    }
    for (file, src) in [
        ("xtask/src/main.rs", TASK),
        ("xtask/src/r1_plan/qualify.rs", COMMAND),
    ] {
        assert_eq!(inv["files"][file], super::hash(src.as_bytes()));
    }
    let mut remaining = BTreeSet::from([
        (
            "xtask::xtask:xtask/src/main.rs:13509:13514:match",
            "task-routes",
        ),
        (
            "xtask::xtask:xtask/src/r1_plan/qualify.rs:10125:10130:match",
            "qualification-routes",
        ),
    ]);
    for record in review["records"].as_array().unwrap() {
        for entry in record["historical_rows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|h| h["reference"] == LEDGER)
        {
            assert_eq!(entry["status"], "E");
            assert_eq!(record["tooling_tier"], "A");
            let op = entry["row"]
                .as_str()
                .unwrap()
                .strip_suffix(" |")
                .unwrap()
                .rsplit_once(" | ")
                .unwrap()
                .1;
            assert!(remaining.remove(&(record["id"].as_str().unwrap(), op)));
        }
    }
    assert!(remaining.is_empty());
}
