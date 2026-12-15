//! Produced-type positional fill for a record literal passed to a generic formal that answers only
//! SOME of the owner's parameters.
//!
//! Owner `Packet<A, S>`. The call `pass(Packed { a: xs, t: "hello" })` hands the literal to the
//! generic formal `fill<T, K>(p: Packet<List<T>, K>)`. The FIRST owner position is answered by the
//! expected application (`List<T>`, where `T` is the caller's enclosing generic); the SECOND position
//! `K` is left UNANSWERED by the caller — only the literal's own second operand (a concrete `String`)
//! can answer it. The literal's PRODUCED type must therefore be `Packet<List<T>, String>`: position 0
//! keeps the caller's `List<T>` intact (its inner `T` is the enclosing generic, NOT the owner's second
//! parameter), and position 1 is filled positionally with `String`.
//!
//! The regression: the produced type was instantiated with a NAME-KEYED RECURSIVE substitution
//! (`substitute_generics`), which rewrites the already-answered first argument wherever it mentions
//! the substituted name. For the plain spelling (owner's second parameter named `T`, colliding with the
//! enclosing generic) it captured the enclosing `T` inside the applied `List<T>` ->
//! `Packet<List<String>, K>`, and it cannot reach the unanswered `K` placeholder in the second slot.
//! For the alpha-renamed twin (owner's second parameter `V`, no collision) the name-keyed substitution
//! found no `V` inside `Packet<List<T>, K>` and left it entirely -> `Packet<List<T>, K>`, missing the
//! position that the operand should have filled. The fix fills the UNANSWERED owner positions
//! POSITIONALLY on the existing application, preserving the answered arguments intact (no recursion
//! through answered args), so both spellings land on `Packet<List<T>, String>`.
//!
//! The produced resolved type is read off the resolved AST (graph -> fn item -> record-literal node ->
//! its `Resolved` inferred node) through the existing public compile/infer surface — no compiler
//! reflection entry point is added for the test. Like its stage0 siblings, this is an integration
//! target all-target clippy compiles; required CI does not execute Rust integration tests, so it is
//! executed here and cited by run.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer::type_node_label;
use v1_compiler::v1_std_core::{
    diagnostic_to_message, is_error_diagnostic, ExprData, InferredNode, NewlineIndex, Node,
};

/// Owner `Packet<A, S>` with the second parameter spelled `second_param`. The literal
/// `Packed { a: xs, t: "hello" }` is passed to the generic formal `fill<T, K>(p: Packet<List<T>, K>)`
/// that answers only the first owner position.
fn partial_fill_source(second_param: &str) -> Rc<im::Vector<Rc<SourceFile>>> {
    let content = format!(
        "module probe.partial\n\
         \n\
         import std.types {{ Int, String, List }}\n\
         \n\
         type Packet<A, {second_param}>\n\
         \x20 = Packed {{ a: A, t: {second_param} }}\n\
         \x20 | Vacant\n\
         \n\
         fn pass<T>(xs: List<T>) -> Int {{\n\
         \x20 fill(Packed {{ a: xs, t: \"hello\" }})\n\
         }}\n\
         fn fill<T, K>(p: Packet<List<T>, K>) -> Int {{ 1 }}\n"
    );
    Rc::new(
        vec![Rc::new(SourceFile {
            path: "probe.partial.dag".into(),
            content: content.clone(),
        })]
        .into(),
    )
}

fn find_record_lits(n: &Rc<Node>, out: &mut Vec<Rc<Node>>) {
    if matches!(n.expr_data.as_ref(), ExprData::ExprRecordLit { .. }) {
        out.push(n.clone());
    }
    for c in n.children.clone().iter() {
        find_record_lits(c, out);
    }
    if let Some(b) = n.body.clone() {
        find_record_lits(&b, out);
    }
}

fn render(n: &Rc<Node>, si: &Rc<im::HashMap<String, Rc<NewlineIndex>>>) -> String {
    let head = type_node_label(n.clone(), si.clone());
    if n.children.is_empty() {
        head
    } else {
        let kids: Vec<String> = n.children.iter().map(|c| render(c, si)).collect();
        format!("{}<{}>", head, kids.join(","))
    }
}

/// Compile `partial_fill_source(second_param)` and return the produced resolved type of the `Packed`
/// record literal, as a rendered string. Asserts the module typechecks clean (no blocking diagnostic),
/// so a reader knows the produced type is read from a well-formed, admitted program.
fn produced_type_of_packed(second_param: &str) -> String {
    let res = compile_to_resolved(partial_fill_source(second_param));
    let errors: Vec<String> = res
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| diagnostic_to_message(d.clone()))
        .collect();
    assert!(
        errors.is_empty(),
        "{second_param}: expected clean, got {errors:?}"
    );
    let graph = res.graph.as_ref().expect("resolved graph");
    for m in graph.modules.iter() {
        for item in m.items.iter() {
            let mut lits = Vec::new();
            find_record_lits(item, &mut lits);
            for lit in lits {
                if lit.name == "Packed" {
                    if let Some(InferredNode::Resolved { node }) =
                        lit.inferred.clone().as_ref().map(|x| (**x).clone())
                    {
                        return render(&node, &res.source_indices);
                    }
                }
            }
        }
    }
    panic!("{second_param}: no Packed record literal with a resolved produced type found");
}

#[test]
fn produced_type_fills_unanswered_position_and_preserves_answered_arg() {
    // Plain spelling: owner's second parameter named `T`, colliding with the enclosing generic `T`.
    // The head's name-keyed recursive substitute captured the enclosing T inside the applied List<T>
    // and produced `Packet<List<String>, K>`. The positional fill keeps the answered first argument
    // `List<T>` (with the ENCLOSING T) and fills only the unanswered second position with String.
    assert_eq!(
        produced_type_of_packed("T"),
        "Packet<List<T>,String>",
        "plain spelling: position 0 must keep List<T> (enclosing T), position 1 filled with String"
    );
}

#[test]
fn produced_type_fill_is_name_invariant_under_alpha_rename() {
    // Alpha-renamed twin: owner's second parameter spelled `V` (no collision with the enclosing `T`).
    // The head's name-keyed recursive substitute found no `V` inside Packet<List<T>, K> and left it
    // unfilled -> `Packet<List<T>, K>`. Positional fill keys off POSITION (from the owner's parameter
    // order), not off a name collision, so it reaches the unanswered second position regardless of the
    // parameter spelling and lands on the same Packet<List<T>, String>.
    assert_eq!(
        produced_type_of_packed("V"),
        "Packet<List<T>,String>",
        "alpha twin: fill is positional, must not depend on the owner parameter spelling"
    );
}
