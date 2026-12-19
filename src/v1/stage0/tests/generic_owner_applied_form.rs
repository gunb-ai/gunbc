// Discriminator for the roadmap piece
// a-generic-owner-applied-to-its-arguments-has-one-owner-defined-form (#18119).
//
// The piece claims that a written generic owner applied to its grounded arguments has ONE
// owner-defined constructible form whose inferred payload equals the ANNOTATED twin's, and that
// the construction is v1.compiler.infer_resolve::resolve_node on the written application. The
// census/claim lane can only read blocking counts, so it cannot observe the resolved payload.
// This stage0 cargo test reads the payload directly and IS the discriminator.
//
// Each annotated twin is a REAL annotation taken from the COMPILED graph: PROBE_SOURCE declares
// two fns whose return types are annotated `FreeMonoid<String>` and `Witness<List<String>>`. We
// read the compiler's own resolution of those annotations (`TypedModule.items[..].inferred`) and
// compare it against an INDEPENDENTLY constructed written `Owner<grounded args>` node pushed
// through resolve_node. The equality is therefore agreement with a genuine annotation, not
// repeatability of one synthetic node.
//
// It is a CONTRAST, not a production mutation: there is no production change to mutate (the
// construction already exists), so no red-control ref is needed -- the "production files only"
// red-ref rule applies to PRs that change production. Within one green execution, for each owner,
// resolve_node on the written Owner<grounded args> yields the SAME resolved payload as the
// compiler-derived annotation. Substituting the direct generic_declaration_application construction
// LOSES that agreement for Witness -- it stamps the substituted coproduct arms (Holds | Violates),
// not the applied argument -- while for FreeMonoid the direct application agrees, because that
// owner already resolves to the arms. The applied argument is read through its RESOLVED slot only,
// and `applied_argument_ground` requires every hop on the argument spine to be `Resolved` (a bare
// leaf, a none/error slot, or a non-ground bare node fails the test) -- there is no `Option` that is
// Some-by-construction and no silently-dropped slot, so a negative cannot pass on a node that never
// observed an element. The arms-vs-applied distinction is established POSITIVELY (which shape each
// side is), and the differing-element control first POSITIVELY grounds `String` on the annotated side
// and `Int` on the constructed side through their resolved argument paths, THEN asserts disagreement.

#![allow(clippy::disallowed_macros)]

use std::rc::Rc;

use im::HashMap;
use v1_compiler::cli_run::{resolve_seeded_compile_closure, workspace_root};
use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer_env::{lookup_type_by_name, TypeEnv};
use v1_compiler::v1_compiler_infer_resolve::{generic_declaration_application, resolve_node};
use v1_compiler::v1_std_core::{
    authored_name_at, no_span, Cardinality, Connective, DeclarationMarker, ExprData, InferredNode,
    Node, NodeOccurrenceIdentity, ParsedModuleItemKind,
};

const PROBE_MODULE: &str = "owner_applied_form_probe";

// Two REAL annotated declarations: the return types are the annotations whose compiler-resolved
// payloads are the authoritative twins. Bodies typecheck so the module compiles.
const PROBE_SOURCE: &str = "module owner_applied_form_probe\n\nimport std.types { String, List }\nimport std.algebra { FreeMonoid, Cons, Empty }\nimport v2.std.witness { Witness, Holds, Violates }\n\nfn twin_fm() -> FreeMonoid<String> {\n  Empty\n}\n\nfn twin_witness(xs: List<String>) -> Witness<List<String>> {\n  Holds { value: xs }\n}\n";

struct Probe {
    env: Rc<TypeEnv>,
    fm_twin: Option<Rc<Node>>,
    wit_twin: Option<Rc<Node>>,
}

fn probe() -> Probe {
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
    // The compile closure carries the corpus-wide declared-type-inhabitance UNMODELED advisories
    // (hundreds across std), so emptiness is the wrong gate; a real failure is a missing graph,
    // caught by expect("resolved graph") below.
    let graph = result.graph.as_ref().expect("resolved graph");
    let module = graph
        .modules
        .iter()
        .find(|m| authored_name_at(result.source_indices.clone(), m.module.clone()) == PROBE_MODULE)
        .expect("probe module");
    let twin = |name: &str| -> Option<Rc<Node>> {
        let item = module
            .items
            .iter()
            .find(|it| {
                it.name == name && it.module_item_kind == ParsedModuleItemKind::ModuleItemFunction
            })
            .expect("annotated twin declaration present in probe module");
        // The compiler's own resolution of the return-type annotation.
        resolved_node(&item.inferred)
    };
    Probe {
        env: module.type_env.clone(),
        fm_twin: twin("twin_fm"),
        wit_twin: twin("twin_witness"),
    }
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

// The resolved node of an inferred payload, if it is `Resolved`. Anything else (none, compiler
// error, type variable, divergent) is None so callers FAIL rather than compare a non-resolved side.
fn resolved_node(inferred: &Option<Rc<InferredNode>>) -> Option<Rc<Node>> {
    match inferred.as_deref() {
        Some(InferredNode::Resolved { node }) => Some(node.clone()),
        _ => None,
    }
}

// A structural fingerprint of a resolved node, compared IDENTICALLY for the written application,
// the annotated twin and the direct generic_declaration_application (all are the RESOLVED NODE).
// It descends three ways so it observes both the applied argument and the substituted arms:
//   * each child; and
//   * a child's own resolved (inferred) slot, because the single-child resolution branch
//     (v1.compiler.infer_resolve resolve_node_bounded, the `children == 1` arm) stores the grounded
//     argument in the child's `inferred` with EMPTY children -- a children-only walk sees the owner
//     name only and cannot tell Witness<List<String>> from Witness<List<Int>>; and
//   * the node's own resolved (inferred) payload, so the arms shape (Empty | Cons, Holds | Violates)
//     that resolve stamps in `.inferred` is part of the comparison.
// A depth cap bounds the self-similar `.inferred` recursion (an applied Witness resolves to a node
// whose `.inferred` is that same shape).
const SHAPE_DEPTH: usize = 8;

fn arg_shape(child: &Rc<Node>, depth: usize) -> String {
    if !child.children.is_empty() {
        node_shape(child, depth)
    } else {
        match resolved_node(&child.inferred) {
            Some(inner) => format!("{}:{}", child.name, node_shape(&inner, depth + 1)),
            None => child.name.clone(),
        }
    }
}

fn node_shape(node: &Rc<Node>, depth: usize) -> String {
    if depth > SHAPE_DEPTH {
        return format!("{}..", node.name);
    }
    let parts: Vec<String> = node.children.iter().map(|c| arg_shape(c, depth)).collect();
    let base = if parts.is_empty() {
        node.name.clone()
    } else {
        format!("{}<{}>", node.name, parts.join(","))
    };
    match resolved_node(&node.inferred) {
        Some(inner) => format!("{base}~{}", node_shape(&inner, depth + 1)),
        None => base,
    }
}

// The payload fingerprint, requiring the resolved node to be present. Panics (fails the test) if it
// is absent (none, compiler error, type variable, divergent), so an assertion can never silently
// pass on a non-resolved side.
fn payload_shape(label: &str, node: &Option<Rc<Node>>) -> String {
    match node {
        Some(n) => node_shape(n, 0),
        None => panic!("{label}: payload is not a Resolved node"),
    }
}

// Fingerprint a bare resolved node (the resolve_node / generic_declaration_application outputs,
// which are no longer wrapped in an always-Some Option).
fn shape_of(node: &Rc<Node>) -> String {
    node_shape(node, 0)
}

// The resolve_node output for a written application. Returned as a bare resolved node (NOT an
// Option that is Some by construction): resolve_node always yields a `.resolved` node, so wrapping
// it in Some would let a degenerate node (e.g. a bare leaf) masquerade as a payload. The applied
// argument is required to be genuinely `Resolved` by `applied_argument_ground`, which fails closed.
fn resolve_payload_node(env: &Rc<TypeEnv>, n: &Rc<Node>) -> Rc<Node> {
    resolve_node(n.clone(), env.clone(), PROBE_MODULE.to_string())
        .resolved
        .clone()
}

// The direct generic_declaration_application for the same written application (the CONTRAST side:
// it stamps the substituted coproduct arms). Returned as a bare node, never Some-by-construction.
fn direct_application_node(env: &Rc<TypeEnv>, owner: &str, written: &Rc<Node>) -> Rc<Node> {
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
}

// The single grounded applied-argument carried by a resolved `Owner<grounded args>` payload, read
// through the RESOLVED argument slots and FAILING CLOSED on any non-`Resolved` slot. For
// `Witness<List<String>>` the payload is `Owner{ children:[ slot T (empty, inferred=Resolved{List}) ] }`
// and `List{ children:[ slot T (empty, inferred=Resolved{String}) ] }`, so the spine is
// `owner.children[0].inferred -> List`, then `List.children[0].inferred -> String`. Every hop must be
// a bare slot whose `.inferred` is `Resolved`; a degenerate node (no single applied-argument slot, a
// slot whose inferred is none / a compiler error, or a bare non-ground leaf) PANICS, so the negative
// (assert_ne) cannot pass on a node that never observed an element (the reviewer's `leaf("Witness")`
// counterexample). `String`/`Int` are the grounded element names used by the probe.
fn applied_argument_ground(label: &str, expected_owner: &str, payload: &Rc<Node>) -> String {
    assert_eq!(
        payload.name, expected_owner,
        "{label}: payload root must be the {expected_owner} owner, got {}",
        payload.name
    );
    const MAX_HOPS: usize = 16;
    let mut cur = payload.clone();
    for _ in 0..MAX_HOPS {
        if cur.children.is_empty() {
            // A bare node: either a known ground (String/Int), or a bare slot whose inline inferred
            // still resolves onward, or a fail-closed dead end (non-ground leaf, non-Resolved slot).
            match resolved_node(&cur.inferred) {
                Some(inner) => {
                    cur = inner;
                    continue;
                }
                None => {
                    if cur.name == "String" || cur.name == "Int" {
                        return cur.name.clone();
                    }
                    panic!(
                        "{label}: argument path reached a bare non-ground node '{}' (not a resolved argument)",
                        cur.name
                    );
                }
            }
        }
        if cur.children.len() != 1 {
            panic!(
                "{label}: node '{}' does not expose a single applied-argument slot ({} children)",
                cur.name,
                cur.children.len()
            );
        }
        let slot = &cur.children[0];
        if !slot.children.is_empty() {
            panic!(
                "{label}: applied-argument slot '{}' of '{}' is not a bare slot",
                slot.name, cur.name
            );
        }
        match resolved_node(&slot.inferred) {
            Some(next) => cur = next,
            None => panic!(
                "{label}: applied-argument slot '{}' of '{}' is not Resolved (a none / error / non-resolved slot fails the discriminator)",
                slot.name, cur.name
            ),
        }
    }
    panic!("{label}: applied-argument path exceeded {MAX_HOPS} hops (self-similar resolution)");
}

#[test]
fn free_monoid_written_application_matches_its_annotated_twin_and_direct_application_agrees() {
    let probe = probe();
    let written = applied("FreeMonoid", vec![leaf("String")]);

    let p = resolve_payload_node(&probe.env, &written);
    let p_shape = shape_of(&p);
    let q_shape = payload_shape("FreeMonoid annotated twin", &probe.fm_twin);
    assert_eq!(
        p_shape, q_shape,
        "resolve_node on the written FreeMonoid<String> must equal the compiler-resolved `FreeMonoid<String>` annotation"
    );
    // Positive: both are the arms shape (the coproduct Empty | Cons), not an applied argument.
    assert!(
        p_shape.contains("Empty") && p_shape.contains("Cons"),
        "the FreeMonoid twin payload is the substituted-arms shape (Empty | Cons), got {p_shape}"
    );

    // For FreeMonoid (a non-container, non-keyed parameterized coproduct) the direct
    // generic_declaration_application already resolves to the arms, so it AGREES with the twin.
    let g = direct_application_node(&probe.env, "FreeMonoid", &written);
    let g_shape = shape_of(&g);
    assert_eq!(
        g_shape, q_shape,
        "for FreeMonoid the direct generic_declaration_application must AGREE with the annotated twin (the arms path)"
    );
}

#[test]
fn witness_written_application_matches_twin_but_direct_application_loses_the_agreement() {
    let probe = probe();
    let list_str = applied("List", vec![leaf("String")]);
    let written = applied("Witness", vec![list_str.clone()]);

    let twin_node = probe
        .wit_twin
        .as_ref()
        .unwrap_or_else(|| panic!("Witness annotated twin is not a Resolved payload"));

    let p = resolve_payload_node(&probe.env, &written);
    let p_shape = shape_of(&p);
    let q_shape = payload_shape("Witness annotated twin", &probe.wit_twin);
    assert_eq!(
        p_shape, q_shape,
        "resolve_node on the written Witness<List<String>> must equal the compiler-resolved `Witness<List<String>>` annotation"
    );

    // POSITIVE, through the RESOLVED argument path, on BOTH sides before any disagreement is
    // asserted: the annotated twin AND the written resolve_node payload must each carry a grounded
    // element that resolves to `String`. `applied_argument_ground` fails closed on any non-`Resolved`
    // applied-argument slot, so a degenerate node (a bare leaf, a none/error slot) cannot reach here.
    assert_eq!(
        applied_argument_ground("Witness annotated twin", "Witness", twin_node),
        "String",
        "the annotated Witness twin must resolve its grounded argument to String through its resolved slot"
    );
    assert_eq!(
        applied_argument_ground("Witness written resolve_node", "Witness", &p),
        "String",
        "the written Witness<List<String>> through resolve_node must resolve its grounded argument to String through its resolved slot"
    );
    // The twin (and the written resolve) is the APPLIED-ARGUMENT shape (carries the applied
    // List<String>), NOT the substituted-arms shape (no Holds / Violates).
    assert!(
        p_shape.contains("List") && !p_shape.contains("Holds") && !p_shape.contains("Violates"),
        "the Witness twin payload is the applied-argument shape (carries the applied List), got {p_shape}"
    );

    // The contrast: substituting the direct generic_declaration_application construction stamps
    // the substituted coproduct arms, so the Witness agreement the resolve_node construction holds
    // is LOST. Positively establish it is the arms shape (Holds | Violates) rather than merely
    // "different from" the twin.
    let g = direct_application_node(&probe.env, "Witness", &written);
    let g_shape = shape_of(&g);
    assert!(
        g_shape.contains("Holds") && g_shape.contains("Violates"),
        "the direct generic_declaration_application payload is the substituted-arms shape (Holds | Violates), got {g_shape}"
    );
    assert_ne!(
        g_shape, q_shape,
        "the direct generic_declaration_application must LOSE the Witness agreement (applied argument, not substituted arms)"
    );

    // Differing-element control: a written Witness<List<Int>> must DISAGREE with the List<String>
    // annotation. First POSITIVELY establish the constructed side resolves its grounded argument to
    // `Int` through its resolved slot (fails closed on a degenerate node, so this control cannot pass
    // without ever observing an element), THEN assert the disagreement.
    let list_int = applied("List", vec![leaf("Int")]);
    let written_int = applied("Witness", vec![list_int]);
    let pi = resolve_payload_node(&probe.env, &written_int);
    assert_eq!(
        applied_argument_ground("Witness written List<Int> resolve_node", "Witness", &pi),
        "Int",
        "the written Witness<List<Int>> must resolve its grounded argument to Int through its resolved slot"
    );
    let pi_shape = shape_of(&pi);
    assert_ne!(
        pi_shape, q_shape,
        "a written Witness<List<Int>> must disagree with the List<String> annotation (the grounded element is read through its resolved slot), got {pi_shape}"
    );
}

// The reviewer's counterexample, made a test: a bare `leaf("Witness")` (the kind an unconditional
// `Some(...)` would let through) has NO resolved applied-argument slot, so the differing-element
// control must FAIL CLOSED on it rather than compare a name-only fingerprint. `applied_argument_ground`
// panics because the bare node is not a known ground and carries no `Resolved` inline slot. This is
// what makes `assert_ne` a real discriminator instead of one that passes on a failed resolution.
#[test]
#[should_panic(expected = "bare non-ground")]
fn degenerate_witness_payload_fails_closed_not_silently() {
    let degenerate = leaf("Witness");
    let _ground = applied_argument_ground("degenerate witness", "Witness", &degenerate);
}
