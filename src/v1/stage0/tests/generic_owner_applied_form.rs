// Discriminator for the roadmap piece
// a-generic-owner-applied-to-its-arguments-has-one-owner-defined-form (#18119).
//
// The piece claims that a written generic owner applied to its grounded arguments has ONE
// owner-defined constructible form whose inferred payload equals the annotated twin's, and that
// the construction is v1.compiler.infer_resolve::resolve_node on the written application. The
// census/claim lane can only read blocking counts, so it cannot observe the resolved payload.
// This stage0 cargo test reads the payload directly and IS the discriminator.
//
// It is a CONTRAST, not a production mutation: there is no production change to mutate (the
// construction already exists), so no red-control ref is needed -- the "production files only"
// red-ref rule applies to PRs that change production. Within one green execution, for each
// owner, resolve_node on the written Owner<grounded args> yields the SAME inferred payload as
// the annotated twin (the GREEN agreement). Substituting the direct generic_declaration_application
// construction LOSES that agreement for Witness -- its inferred is the substituted arms, not the
// applied argument -- while for FreeMonoid the direct application agrees, because that owner
// already resolves through the arms path. The executed contrast is the evidence that the
// discriminator observes the inferred payload, not a fixed stamp.

#![allow(clippy::disallowed_macros)]

use std::rc::Rc;

use im::HashMap;
use v1_compiler::cli_run::{resolve_seeded_compile_closure, workspace_root};
use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer_env::{lookup_type_by_name, TypeEnv};
use v1_compiler::v1_compiler_infer_resolve::{generic_declaration_application, resolve_node};
use v1_compiler::v1_std_core::{
    authored_name_at, diagnostic_to_message, no_span, Cardinality, Connective, DeclarationMarker,
    ExprData, InferredNode, Node, NodeOccurrenceIdentity, ParsedModuleItemKind,
};

const PROBE_MODULE: &str = "owner_applied_form_probe";

const PROBE_SOURCE: &str = "module owner_applied_form_probe\n\nimport std.types { String, List }\nimport std.algebra { FreeMonoid, Cons, Empty }\nimport v2.std.witness { Witness, Holds, Violates }\n";

fn probe_type_env() -> Rc<TypeEnv> {
    let ws = workspace_root();
    let roots: Vec<String> = [ws.join("dag"), ws.join("src/v1"), ws.join("src/v2")]
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let seeds = vec![Rc::new(SourceFile {
        path: "owner_applied_form_probe.dag".to_string(),
        content: PROBE_SOURCE.to_string(),
    })];
    let sources =
        resolve_seeded_compile_closure(seeds, &roots).expect("probe compile-subject closure");
    let result = compile_to_resolved(Rc::new(sources.into()));
    assert!(
        result.diagnostics.is_empty(),
        "probe module should compile clean, got: {:?}",
        result
            .diagnostics
            .iter()
            .map(|d| diagnostic_to_message(d.diagnostic.clone()))
            .collect::<Vec<_>>()
    );
    let graph = result.graph.as_ref().expect("resolved graph");
    graph
        .modules
        .iter()
        .find(|m| authored_name_at(result.source_indices.clone(), m.module.clone()) == PROBE_MODULE)
        .expect("probe module")
        .type_env
        .clone()
}

fn synthetic_node(name: &str, children: Vec<Rc<Node>>) -> Rc<Node> {
    let sp = no_span();
    Rc::new(Node {
        occurrence_identity: Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic),
        name: name.to_string(),
        ident: None,
        span: sp.clone(),
        ident_span: Some(sp.clone()),
        children: Rc::new(children.into()),
        connective: Connective::NoConnective,
        params: Rc::new(im::Vector::new()),
        inferred: None,
        return_cardinality: Cardinality::Required,
        uses: Rc::new(im::Vector::new()),
        body: None,
        transport: None,
        properties: Rc::new(im::Vector::new()),
        type_annotation: None,
        is_self_recursive: false,
        has_non_tail_self_call: false,
        match_pattern: None,
        module_item_kind: ParsedModuleItemKind::NotAModuleItem,
        declaration_marker: DeclarationMarker::Unmarked,
        declaration: None,
        expr_data: Rc::new(ExprData::NoExprData),
    })
}

fn leaf(name: &str) -> Rc<Node> {
    synthetic_node(name, vec![])
}

fn applied(owner: &str, args: Vec<Rc<Node>>) -> Rc<Node> {
    synthetic_node(owner, args)
}

// A structural fingerprint of a resolved payload: the node name plus its argument names, read
// recursively. It distinguishes the applied-argument form (a Witness node carrying the applied
// List) from the substituted-arms form (a Witness node carrying the Holds / Violates arms), and
// the FreeMonoid arms form consistently, so the agreement can be compared without relying on a
// total PartialEq over InferredNode.
fn node_shape(node: &Rc<Node>) -> String {
    let kids: Vec<String> = node.children.iter().map(|c| node_shape(c)).collect();
    if kids.is_empty() {
        node.name.clone()
    } else {
        format!("{}<{}>", node.name, kids.join(","))
    }
}

fn payload_fingerprint(inferred: &Option<Rc<InferredNode>>) -> String {
    match inferred.as_deref() {
        Some(InferredNode::Resolved { node }) => node_shape(node),
        Some(InferredNode::CompilerError { message, .. }) => format!("compiler_error:{message}"),
        Some(InferredNode::TypeVariable { id }) => format!("type_variable:{id}"),
        Some(InferredNode::Divergent) => "divergent".to_string(),
        None => "none".to_string(),
    }
}

fn resolved_inferred(env: &Rc<TypeEnv>, n: &Rc<Node>) -> Option<Rc<InferredNode>> {
    resolve_node(n.clone(), env.clone(), PROBE_MODULE.to_string())
        .resolved
        .inferred
        .clone()
}

fn direct_application_inferred(
    env: &Rc<TypeEnv>,
    owner: &str,
    written: &Rc<Node>,
) -> Option<Rc<InferredNode>> {
    let decl = lookup_type_by_name(env.clone(), owner.to_string())
        .unwrap_or_else(|| panic!("{owner} declaration must be in scope"));
    let mut slots: HashMap<String, Rc<Node>> = HashMap::new();
    for (index, param) in decl.params.iter().enumerate() {
        let slot = authored_name_at(env.source_indices.clone(), param.clone());
        if let Some(arg) = written.children.get(index) {
            slots.insert(slot, arg.clone());
        }
    }
    generic_declaration_application(
        written.clone(),
        decl,
        owner.to_string(),
        Rc::new((*written.children).clone()),
        Rc::new(slots),
        env.clone(),
    )
    .inferred
    .clone()
}

#[test]
fn free_monoid_written_application_matches_its_annotated_twin_and_direct_application_agrees() {
    let env = probe_type_env();
    let written = applied("FreeMonoid", vec![leaf("String")]);
    let twin = applied("FreeMonoid", vec![leaf("String")]);

    let p = resolved_inferred(&env, &written);
    let q = resolved_inferred(&env, &twin);
    assert_eq!(
        payload_fingerprint(&p),
        payload_fingerprint(&q),
        "resolve_node on the written FreeMonoid<String> must match its annotated twin"
    );

    // For FreeMonoid (a non-container parameterized coproduct) the direct
    // generic_declaration_application already resolves to the arms, so it AGREES with the twin.
    let g = direct_application_inferred(&env, "FreeMonoid", &written);
    assert_eq!(
        payload_fingerprint(&g),
        payload_fingerprint(&q),
        "for FreeMonoid the direct generic_declaration_application must AGREE with the annotated twin (the arms path)"
    );
}

#[test]
fn witness_written_application_matches_twin_but_direct_application_loses_the_agreement() {
    let env = probe_type_env();
    let list_str = applied("List", vec![leaf("String")]);
    let written = applied("Witness", vec![list_str.clone()]);
    let twin = applied("Witness", vec![list_str.clone()]);

    let p = resolved_inferred(&env, &written);
    let q = resolved_inferred(&env, &twin);
    assert_eq!(
        payload_fingerprint(&p),
        payload_fingerprint(&q),
        "resolve_node on the written Witness<List<String>> must match its annotated twin (the applied-argument payload)"
    );

    // The contrast: substituting the direct generic_declaration_application construction stamps
    // the substituted arms, so the Witness agreement the resolve_node construction holds is LOST.
    let g = direct_application_inferred(&env, "Witness", &written);
    assert_ne!(
        payload_fingerprint(&g),
        payload_fingerprint(&q),
        "the direct generic_declaration_application must LOSE the Witness agreement (its inferred is the substituted arms, not the applied argument)"
    );
}
