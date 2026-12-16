// Supplementary stage0 coverage for gunbc.planning.piece::symbol_index_declaration_identity.
//
// The owed claim modules drive the decision and the fold through compiled specimens. This file
// supplements them by calling the two authorities directly, so a regression that keeps the compiled
// route green while breaking the decision itself (for example collapsing two declarations that share
// a name) is caught at the unit grain: the rule is that two copies of ONE declaration -- equal only
// when both carry that declaration's own minted occurrence identity -- are one candidate, while two
// declarations sharing a name, or anything wearing OccurrenceSynthetic, are always two.
//
// Red on main: `module_path_owner_binding_decide` there took a list of module-path labels and
// counted them, so rows 1 and 2 could not even be expressed, and the fold's replacement row could not
// be expressed either (there was no declared-occurrence parameter to carry identity into
// `symbol_index_track_global_bare`). See the PR body for the behavioural red on the compile route.

use std::rc::Rc;
use v1_compiler::std_induction::SubValueRelation;
use v1_compiler::std_occurrence_identity::{NodeOccurrenceIdentity, OccurrenceId};
use v1_compiler::v1_compiler_infer::nominal_ref_node_declared;
use v1_compiler::v1_compiler_infer_env::{
    global_bare_candidates_declare, symbol_index_track_global_bare, GlobalBareCandidate,
    GlobalBareLookupState, TypeBinding,
};
use v1_compiler::v1_compiler_infer_occurrence_binding::{
    module_path_owner_binding_decide, module_path_owner_bindings_are_one,
    ModulePathBindingProjection, ModulePathOwnerBinding,
};
use v1_compiler::v1_std_core::{no_span, Node, ParsedModuleItemKind};

fn minted(value: i64) -> Rc<NodeOccurrenceIdentity> {
    Rc::new(NodeOccurrenceIdentity::OccurrenceMinted {
        id: OccurrenceId { value },
    })
}

fn owner(owner: &str, identity: Rc<NodeOccurrenceIdentity>) -> Rc<ModulePathOwnerBinding> {
    Rc::new(ModulePathOwnerBinding {
        owner: owner.to_string(),
        declaration: identity,
    })
}

fn decided_count(owners: Vec<Rc<ModulePathOwnerBinding>>) -> usize {
    match &*module_path_owner_binding_decide(Rc::new(owners.into())) {
        ModulePathBindingProjection::ModulePathBindingMiss => 0,
        ModulePathBindingProjection::ModulePathBindingHit { owner: _ } => 1,
        ModulePathBindingProjection::ModulePathBindingAmbiguous { owners } => owners.len(),
    }
}

fn declared_item(name: &str, identity: Rc<NodeOccurrenceIdentity>, realized: bool) -> Rc<Node> {
    let projected = nominal_ref_node_declared(
        name.to_string(),
        no_span(),
        Some(no_span()),
        ParsedModuleItemKind::NotAModuleItem,
        identity,
    );
    Rc::new(Node {
        body: if realized {
            Some(projected.clone())
        } else {
            None
        },
        ..(*projected).clone()
    })
}

fn binding(name: &str, identity: Rc<NodeOccurrenceIdentity>, realized: bool) -> Rc<TypeBinding> {
    Rc::new(TypeBinding {
        name: name.to_string(),
        resolved: declared_item(name, identity, realized),
        provenance: Rc::new(SubValueRelation::SubValueUnknown),
        alias_rhs: None,
    })
}

fn bare_state(
    index: &Rc<im::HashMap<String, Rc<GlobalBareLookupState>>>,
    name: &str,
) -> Option<GlobalBareLookupState> {
    index.get(name).map(|state| (**state).clone())
}

fn candidate_list(state: &GlobalBareLookupState) -> Rc<im::Vector<Rc<GlobalBareCandidate>>> {
    match state {
        GlobalBareLookupState::GlobalBareAmbiguousBinding { candidates } => candidates.clone(),
        other => panic!("expected an ambiguous state, got {:?}", other),
    }
}

#[test]
fn one_declaration_carried_twice_is_one_owner() {
    let carriers = vec![owner("probe.p1", minted(4)), owner("probe.p1", minted(4))];
    assert_eq!(
        decided_count(carriers.clone()),
        1,
        "one declaration's two copies are one owner"
    );
    match &*module_path_owner_binding_decide(Rc::new(carriers.into())) {
        ModulePathBindingProjection::ModulePathBindingHit { owner } => {
            assert_eq!(owner, "probe.p1")
        }
        other => panic!("expected one owner, got {:?}", other),
    }
}

#[test]
fn two_declarations_sharing_a_name_are_never_one_owner() {
    let carriers = vec![owner("probe.p2", minted(4)), owner("probe.p2", minted(7))];
    assert_eq!(
        decided_count(carriers),
        2,
        "a shared label must not merge two declarations -- this is the duplicate the label count hid"
    );
}

#[test]
fn synthetic_identity_is_never_an_identity() {
    let synthetic = Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic);
    let a = owner("probe.s", synthetic.clone());
    let b = owner("probe.s", synthetic.clone());
    assert!(!module_path_owner_bindings_are_one(a.clone(), b.clone()));
    assert_eq!(
        decided_count(vec![a, b]),
        2,
        "fail closed: nothing to compare is two candidates"
    );
    let minted_side = owner("probe.s", minted(9));
    assert!(
        !module_path_owner_bindings_are_one(
            owner(
                "probe.s",
                Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic)
            ),
            minted_side.clone()
        ),
        "a synthetic never equals a minted identity"
    );
}

#[test]
fn the_fold_replaces_the_projection_with_the_realized_copy_of_one_declaration() {
    let empty = Rc::new(im::HashMap::new());
    let once = symbol_index_track_global_bare(
        empty.clone(),
        "probe.p3".to_string(),
        binding("local_data", minted(4), false),
    );
    let twice = symbol_index_track_global_bare(
        once.clone(),
        "probe.p3".to_string(),
        binding("local_data", minted(4), true),
    );
    // The env pass writes the body-less projection; the realized fold must SUPERSEDE that
    // projection with the body-bearing copy of the same declaration, not add a second candidate
    // beside it. So the state stays Unique and its binding gains the body.
    match bare_state(&once, "local_data") {
        Some(GlobalBareLookupState::GlobalBareUniqueBinding { binding, .. }) => {
            assert!(
                binding.resolved.body.is_none(),
                "the env pass carries the projection"
            );
        }
        other => panic!(
            "one declaration must stay Unique after the projection, got {:?}",
            other
        ),
    }
    match bare_state(&twice, "local_data") {
        Some(GlobalBareLookupState::GlobalBareUniqueBinding {
            module_path,
            binding,
        }) => {
            assert_eq!(module_path, "probe.p3");
            assert!(
                binding.resolved.body.is_some(),
                "the body-bearing representative is kept"
            );
        }
        other => panic!("one declaration must stay Unique, got {:?}", other),
    }
}

#[test]
fn the_fold_keeps_two_genuine_declarations_ambiguous() {
    let empty = Rc::new(im::HashMap::new());
    let once = symbol_index_track_global_bare(
        empty.clone(),
        "probe.p4".to_string(),
        binding("local_data", minted(4), false),
    );
    let twice = symbol_index_track_global_bare(
        once.clone(),
        "probe.p4".to_string(),
        binding("local_data", minted(7), true),
    );
    match bare_state(&twice, "local_data") {
        Some(GlobalBareLookupState::GlobalBareAmbiguousBinding { candidates }) => {
            let candidates = candidate_list(&GlobalBareLookupState::GlobalBareAmbiguousBinding {
                candidates: candidates.clone(),
            });
            assert_eq!(
                candidates.len(),
                2,
                "distinct minted identities are two declarations"
            );
            assert!(global_bare_candidates_declare(
                candidates.clone(),
                "probe.p4".to_string(),
                binding("local_data", minted(4), false),
            ));
            assert!(!global_bare_candidates_declare(
                candidates.clone(),
                "probe.p4".to_string(),
                binding("local_data", minted(11), false),
            ));
        }
        other => panic!("two declarations must stay Ambiguous, got {:?}", other),
    }
}
