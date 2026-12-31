//! Test-only storage substitution. Compile the actual checked-in grammar and
//! interning fold, including their own result types, into the test binary.
//! Only OUT_DIR changes. A changed parser input contract fails this trial.
use quote::quote;
use std::{env, fs, path::PathBuf};
use syn::visit_mut::{self, VisitMut};
use syn::{parse_quote, ExprCall, ExprStruct, Item, Type};

#[derive(Default)]
struct TokenStorage {
    types: usize,
    empty: usize,
    lexer_init: usize,
}

impl VisitMut for TokenStorage {
    fn visit_type_mut(&mut self, ty: &mut Type) {
        if *ty == parse_quote!(Rc<Vec<Rc<Token>>>)
            || *ty == parse_quote!(Rc<Vec<Rc<crate::v1_std_core::Token>>>)
        {
            *ty = parse_quote!(Rc<crate::LeafTokens>);
            self.types += 1;
        } else {
            visit_mut::visit_type_mut(self, ty);
        }
    }

    fn visit_expr_call_mut(&mut self, expr: &mut ExprCall) {
        if *expr.func == parse_quote!(tokenize_loop) {
            assert_eq!(expr.args[1], parse_quote!(Rc::new(vec![])));
            expr.args[1] = parse_quote!(Rc::new(crate::LeafTokens::default()));
            self.lexer_init += 1;
        }
        visit_mut::visit_expr_call_mut(self, expr);
    }

    fn visit_expr_struct_mut(&mut self, expr: &mut ExprStruct) {
        if expr.path.is_ident("TokenStream") {
            for field in &mut expr.fields {
                if field.member == syn::Member::Named(parse_quote!(all))
                    && field.expr == parse_quote!(Rc::new(vec![]))
                {
                    field.expr = parse_quote!(Rc::new(crate::LeafTokens::default()));
                    self.empty += 1;
                }
            }
        }
        visit_mut::visit_expr_struct_mut(self, expr);
    }
}

fn source(name: &str) -> syn::File {
    println!("cargo:rerun-if-changed=../../src/{name}.rs");
    let text = fs::read_to_string(format!("../../src/{name}.rs")).unwrap();
    syn::parse_file(&text).unwrap()
}

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut core = source("v1_std_core");
    core.items.retain(|item| match item {
        Item::Struct(s) => s.ident == "ModuleTokens",
        Item::Fn(f) => f.sig.ident == "pre_intern_tokens",
        _ => false,
    });
    assert_eq!(core.items.len(), 2);
    let mut parser = source("v1_compiler_parse");
    let mut storage = TokenStorage::default();
    storage.visit_file_mut(&mut core);
    assert_eq!(storage.types, 2, "module input and pre-interning");
    storage.visit_file_mut(&mut parser);
    assert_eq!(
        storage.types, 7,
        "expected five token vector sites in the parser"
    );
    assert_eq!(storage.empty, 1, "expected one empty token stream");
    let mut lexer = source("v1_compiler_tokenize");
    storage.visit_file_mut(&mut lexer);
    assert_eq!(
        storage.types, 14,
        "expected seven token vector sites in the lexer"
    );
    assert_eq!(storage.lexer_init, 1, "expected one token accumulator");
    fs::write(out.join("leaf_lexer.rs"), quote!(#lexer).to_string()).unwrap();
    fs::write(out.join("leaf_core.rs"), quote!(#core).to_string()).unwrap();
    fs::write(out.join("leaf_parser.rs"), quote!(#parser).to_string()).unwrap();
}
