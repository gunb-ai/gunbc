// Tests of the one effect pass, v1.compiler.infer_service expand_transitive_services: a resource a
// callee reaches reaches its callers, and a call through a callable value is a cause, never an absence.
// Run with cargo test -p v1-compiler --test effect_analysis_reaches_resources_and_callable_values.
// Required CI compiles this target with all-target clippy and does not execute Rust integration tests.

use std::rc::Rc;

use v1_compiler::std_decl_ref::{DeclField, DeclarationRef};
use v1_compiler::std_types::SourceSpan;
use v1_compiler::v1_compiler_infer_items::{
    reached_resources_of, ItemInfo, ItemKind, ResourceRequirement,
};
use v1_compiler::v1_compiler_infer_service::{
    expand_transitive_services_loop, expansion_pass_bound, total_effect_count,
    unjoinable_callee_edges, CalleeEdge, EffectIncompleteness, ItemCallees, ModuleCallees,
    ServiceEffectAnalysis,
};
use v1_compiler::v1_rt::VecCompat;
use v1_compiler::v1_std_core::{
    callable_identity, make_named_expr_node, DeclaredCallableIdentity, ExprData, Node,
    NodeOccurrenceIdentity,
};

fn vecv<T: Clone>(xs: Vec<T>) -> im::Vector<T> {
    xs.into_iter().collect()
}

fn span() -> Rc<SourceSpan> {
    Rc::new(SourceSpan {
        file: "specimen.dag".to_string(),
        start: 0,
        end: 8,
    })
}

fn ident(module: &str, name: &str) -> Rc<DeclaredCallableIdentity> {
    Rc::new(DeclaredCallableIdentity {
        owner_module_path: module.to_string(),
        decl_name: name.to_string(),
    })
}

fn key(module: &str, name: &str) -> String {
    callable_identity(ident(module, name))
}

fn resource_node(name: &str, declaration: Option<Rc<DeclarationRef>>) -> Rc<Node> {
    let mut node = (*make_named_expr_node(
        Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic),
        name.to_string(),
        Rc::new(ExprData::NoExprData),
        Rc::new(im::Vector::new()),
        None,
        span(),
        span(),
    ))
    .clone();
    node.declaration = declaration;
    Rc::new(node)
}

fn declaration(module_path: &str, decl_name: &str) -> Rc<DeclarationRef> {
    Rc::new(DeclarationRef {
        module_path: module_path.to_string(),
        decl_name: decl_name.to_string(),
        field: Rc::new(DeclField::WholeDeclaration),
    })
}

fn requirement(binding: &str, resource: Rc<Node>) -> Rc<ResourceRequirement> {
    Rc::new(ResourceRequirement {
        binding_name: binding.to_string(),
        resource,
    })
}

fn item(module: &str, name: &str, declared: Vec<Rc<ResourceRequirement>>) -> Rc<ItemInfo> {
    let declared: Rc<im::Vector<Rc<ResourceRequirement>>> = Rc::new(vecv(declared));
    let reached = reached_resources_of(declared.clone(), module.to_string());
    Rc::new(ItemInfo {
        name: name.to_string(),
        module_name: module.to_string(),
        kind: ItemKind::FnItem,
        service_names: Rc::new(im::Vector::new()),
        resource_requirements: declared,
        reached_resources: reached,
        params: Rc::new(im::Vector::new()),
        is_self_recursive: false,
        has_non_tail_self_call: false,
    })
}

fn resolved_caller(module: &str, name: &str, callees: Vec<(&str, &str)>) -> Rc<ItemCallees> {
    let edges: Vec<Rc<CalleeEdge>> = callees
        .into_iter()
        .map(|(cm, cn)| {
            Rc::new(CalleeEdge::ResolvedCallee {
                identity: ident(cm, cn),
                call_site: span(),
            })
        })
        .collect();
    Rc::new(ItemCallees {
        item_identity: ident(module, name),
        has_body: true,
        called: Rc::new(vecv(edges)),
    })
}

fn body_of(module: &str, name: &str, edges: Vec<Rc<CalleeEdge>>) -> Rc<ItemCallees> {
    Rc::new(ItemCallees {
        item_identity: ident(module, name),
        has_body: true,
        called: Rc::new(vecv(edges)),
    })
}

fn registry_of(items: Vec<Rc<ItemInfo>>) -> im::HashMap<String, Rc<ItemInfo>> {
    items
        .into_iter()
        .map(|info| {
            (
                key(info.module_name.as_str(), info.name.as_str()),
                info.clone(),
            )
        })
        .collect()
}

fn one_module(items: Vec<Rc<ItemCallees>>) -> Rc<im::Vector<Rc<ModuleCallees>>> {
    Rc::new(im::vector![Rc::new(ModuleCallees {
        items: Rc::new(vecv(items)),
    })])
}

fn run_pass(
    callees: Rc<im::Vector<Rc<ModuleCallees>>>,
    registry: im::HashMap<String, Rc<ItemInfo>>,
) -> Rc<ServiceEffectAnalysis> {
    let bound = expansion_pass_bound(Rc::new(registry.clone()));
    let before = total_effect_count(Rc::new(registry.clone()));
    expand_transitive_services_loop(callees, Rc::new(registry), bound, before)
}

fn row<'a>(
    analysis: &'a ServiceEffectAnalysis,
    module: &str,
    name: &str,
) -> Option<&'a Rc<ItemInfo>> {
    let registry = match analysis {
        ServiceEffectAnalysis::EffectsComplete { registry } => registry,
        ServiceEffectAnalysis::EffectsIncomplete { partial, .. } => partial,
    };
    registry.get(&key(module, name))
}

fn reached_names(analysis: &ServiceEffectAnalysis, module: &str, name: &str) -> Vec<String> {
    match row(analysis, module, name) {
        Some(info) => info
            .reached_resources
            .iter()
            .map(|e| e.requirement.resource.name.clone())
            .collect(),
        None => vec!["<absent>".to_string()],
    }
}

fn declared_names(analysis: &ServiceEffectAnalysis, module: &str, name: &str) -> Vec<String> {
    match row(analysis, module, name) {
        Some(info) => info
            .resource_requirements
            .iter()
            .map(|r| r.resource.name.clone())
            .collect(),
        None => vec!["<absent>".to_string()],
    }
}

#[test]
fn a_resource_reached_through_one_helper_reaches_its_caller() {
    let clock = requirement("clk", resource_node("specimen.Clock", None));
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.mid", "f1", vec![]),
        item("specimen.leaf", "f2", vec![clock]),
    ]);
    let callees = one_module(vec![
        resolved_caller("specimen.top", "f0", vec![("specimen.mid", "f1")]),
        resolved_caller("specimen.mid", "f1", vec![("specimen.leaf", "f2")]),
        resolved_caller("specimen.leaf", "f2", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert!(matches!(
        &*analysis,
        ServiceEffectAnalysis::EffectsComplete { .. }
    ));
    assert_eq!(
        reached_names(&analysis, "specimen.mid", "f1"),
        vec!["specimen.Clock"]
    );
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        vec!["specimen.Clock"]
    );
    assert_eq!(
        declared_names(&analysis, "specimen.top", "f0"),
        Vec::<String>::new()
    );
}

#[test]
fn a_resource_reached_through_two_helpers_reaches_the_top() {
    let clock = requirement("clk", resource_node("specimen.Clock", None));
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.mid1", "f1", vec![]),
        item("specimen.mid2", "f2", vec![]),
        item("specimen.leaf", "f3", vec![clock]),
    ]);
    let callees = one_module(vec![
        resolved_caller("specimen.top", "f0", vec![("specimen.mid1", "f1")]),
        resolved_caller("specimen.mid1", "f1", vec![("specimen.mid2", "f2")]),
        resolved_caller("specimen.mid2", "f2", vec![("specimen.leaf", "f3")]),
        resolved_caller("specimen.leaf", "f3", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert!(matches!(
        &*analysis,
        ServiceEffectAnalysis::EffectsComplete { .. }
    ));
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        vec!["specimen.Clock"]
    );
}

#[test]
fn an_effect_free_chain_stays_complete_with_no_effects() {
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.mid", "f1", vec![]),
        item("specimen.leaf", "f2", vec![]),
    ]);
    let callees = one_module(vec![
        resolved_caller("specimen.top", "f0", vec![("specimen.mid", "f1")]),
        resolved_caller("specimen.mid", "f1", vec![("specimen.leaf", "f2")]),
        resolved_caller("specimen.leaf", "f2", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert!(matches!(
        &*analysis,
        ServiceEffectAnalysis::EffectsComplete { .. }
    ));
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        Vec::<String>::new()
    );
}

#[test]
fn a_helper_declaring_the_same_resource_gains_no_second_requirement() {
    let clock = requirement("clk", resource_node("specimen.Clock", None));
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![clock.clone()]),
        item("specimen.leaf", "f1", vec![clock]),
    ]);
    let callees = one_module(vec![
        resolved_caller("specimen.top", "f0", vec![("specimen.leaf", "f1")]),
        resolved_caller("specimen.leaf", "f1", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        vec!["specimen.Clock"]
    );
}

#[test]
fn two_same_named_resources_from_different_modules_both_reach_the_caller() {
    let left = requirement(
        "clk",
        resource_node("Clock", Some(declaration("specimen.left", "Clock"))),
    );
    let right = requirement(
        "clk",
        resource_node("Clock", Some(declaration("specimen.right", "Clock"))),
    );
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.left", "f1", vec![left]),
        item("specimen.right", "f2", vec![right]),
    ]);
    let callees = one_module(vec![
        resolved_caller(
            "specimen.top",
            "f0",
            vec![("specimen.left", "f1"), ("specimen.right", "f2")],
        ),
        resolved_caller("specimen.left", "f1", vec![]),
        resolved_caller("specimen.right", "f2", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        vec!["Clock".to_string(), "Clock".to_string()]
    );
}

#[test]
fn two_bare_named_resources_from_different_modules_are_not_merged() {
    let left = requirement("clk", resource_node("Clock", None));
    let right = requirement("clk", resource_node("Clock", None));
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.left", "f1", vec![left]),
        item("specimen.right", "f2", vec![right]),
    ]);
    let callees = one_module(vec![
        resolved_caller(
            "specimen.top",
            "f0",
            vec![("specimen.left", "f1"), ("specimen.right", "f2")],
        ),
        resolved_caller("specimen.left", "f1", vec![]),
        resolved_caller("specimen.right", "f2", vec![]),
    ]);
    let analysis = run_pass(callees, registry);
    assert_eq!(
        reached_names(&analysis, "specimen.top", "f0"),
        vec!["Clock".to_string(), "Clock".to_string()]
    );
}

#[test]
fn a_function_value_call_is_a_cause_naming_its_caller_and_call_site() {
    let registry = registry_of(vec![item("specimen.top", "f0", vec![])]);
    let callees = one_module(vec![body_of(
        "specimen.top",
        "f0",
        vec![Rc::new(CalleeEdge::FunctionValueCallee {
            call_site: span(),
        })],
    )]);
    let causes = unjoinable_callee_edges(callees.clone(), Rc::new(registry.clone()));
    assert_eq!(causes.len(), 1);
    match &*causes.first().unwrap().clone() {
        EffectIncompleteness::FunctionValueEffectsUnresolved { caller, call_site } => {
            assert_eq!(caller.decl_name, "f0");
            assert_eq!(call_site.file, "specimen.dag");
        }
        other => panic!("expected a function-value cause, met {:?}", other),
    }
}

#[test]
fn a_local_binding_call_is_a_cause_naming_the_binding() {
    let registry = registry_of(vec![item("specimen.top", "f0", vec![])]);
    let callees = one_module(vec![body_of(
        "specimen.top",
        "f0",
        vec![Rc::new(CalleeEdge::LocalBindingCallee {
            name: "handler".to_string(),
            call_site: span(),
        })],
    )]);
    let causes = unjoinable_callee_edges(callees, Rc::new(registry));
    match &*causes.first().unwrap().clone() {
        EffectIncompleteness::LocalBindingEffectsUnresolved {
            name,
            call_site,
            caller: _,
        } => {
            assert_eq!(name, "handler");
            assert_eq!(call_site.start, 0);
        }
        other => panic!("expected a local-binding cause, met {:?}", other),
    }
}

#[test]
fn an_unfinished_expansion_is_reported_incomplete_not_complete() {
    let clock = requirement("clk", resource_node("specimen.Clock", None));
    let registry = registry_of(vec![
        item("specimen.top", "f0", vec![]),
        item("specimen.mid", "f1", vec![]),
        item("specimen.leaf", "f2", vec![clock]),
    ]);
    let callees = one_module(vec![
        resolved_caller("specimen.top", "f0", vec![("specimen.mid", "f1")]),
        resolved_caller("specimen.mid", "f1", vec![("specimen.leaf", "f2")]),
        resolved_caller("specimen.leaf", "f2", vec![]),
    ]);
    let before = total_effect_count(Rc::new(registry.clone()));
    let analysis = expand_transitive_services_loop(callees, Rc::new(registry), 1, before);
    assert!(matches!(
        &*analysis,
        ServiceEffectAnalysis::EffectsIncomplete { .. }
    ));
}
