use std::rc::Rc;
use v1_compiler::v1_compiler_trait_derive_emit::{
    v1_map_key_head_names_in_type_expr, v1_map_key_nested_names_in_type_expr,
};
use v1_compiler::v1_std_core::{kernel_span, string_type, Node};

fn named(name: &str, children: Vec<Rc<Node>>) -> Rc<Node> {
    let span = kernel_span(name.to_owned());
    Rc::new(Node {
        name: name.to_owned(),
        span: span.clone(),
        ident_span: Some(span),
        children: Rc::new(children.into_iter().collect()),
        ..(*string_type()).clone()
    })
}

#[test]
fn qualified_standard_maps_require_key_derives_and_generic_bounds() {
    for name in [
        "Map",
        "std.types.Map",
        "std.algebra.FinitelySupportedFunction",
        "std.algebra.PartialFunction",
    ] {
        let map = named(name, vec![named("K", vec![]), named("V", vec![])]);
        let heads = v1_map_key_head_names_in_type_expr(map.clone(), Default::default());
        let bounds = v1_map_key_nested_names_in_type_expr(map, Default::default());
        assert_eq!(
            heads.iter().map(String::as_str).collect::<Vec<_>>(),
            ["K"],
            "{name}"
        );
        assert_eq!(
            bounds.iter().map(String::as_str).collect::<Vec<_>>(),
            ["K"],
            "{name}"
        );
    }
}

#[test]
fn unrelated_types_do_not_gain_standard_map_bounds() {
    for name in ["other.Map", "std.algebra.Map", "other.PartialFunction"] {
        let map = named(name, vec![named("K", vec![]), named("V", vec![])]);
        assert!(v1_map_key_head_names_in_type_expr(map.clone(), Default::default()).is_empty());
        assert!(v1_map_key_nested_names_in_type_expr(map, Default::default()).is_empty());
    }
}
