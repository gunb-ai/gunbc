// Controls over the production route: real .dag modules (four sources each: a resource
// declaration, a leaf, a helper and a top) go through compile_to_resolved, and the rows are read
// back from the registry the pass publishes. Run with
// cargo test -p v1-compiler --test effect_analysis_reaches_resources_and_callable_values.
// Required CI compiles this target with all-target clippy and does not execute Rust integration tests.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer_items::ItemInfo;

fn source(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

fn row_in(
    graph_registry: &im::HashMap<String, Rc<ItemInfo>>,
    module: &str,
    decl: &str,
) -> Rc<ItemInfo> {
    let mut rows = graph_registry
        .values()
        .filter(|info| info.module_name == module && info.name == decl)
        .peekable();
    match rows.next() {
        Some(info) => info.clone(),
        None => panic!("no published row for '{module}.{decl}'"),
    }
}

#[test]
fn a_resource_reached_through_a_helper_reaches_the_top_in_the_published_registry() {
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "std/resources.dag",
            "module std.resources\nresource Clock {\n  kind: Observation\n  mode: Read\n  acquire {}\n  release {}\n}\n",
        ),
        source(
            "setsw/reachleaf.dag",
            "module setsw.reachleaf\nfn reach_leaf(tag: String) -> String\n  uses clk: std.resources.Clock\n{ tag }\n",
        ),
        source(
            "setsw/reachmid.dag",
            "module setsw.reachmid\nimport setsw.reachleaf { reach_leaf }\nfn reach_mid(tag: String) -> String { reach_leaf(tag: tag) }\n",
        ),
        source(
            "setsw/reachtop.dag",
            "module setsw.reachtop\nimport setsw.reachmid { reach_mid }\nfn reach_top(tag: String) -> String { reach_mid(tag: tag) }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the three-module closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    assert_eq!(
        reached_keys_of("setsw.reachleaf", "reach_leaf"),
        vec!["d:std.resources.Clock".to_string()],
        "the leaf that declares the use carries its own reach, keyed by the resource declaration"
    );
    assert_eq!(
        reached_keys_of("setsw.reachmid", "reach_mid"),
        vec!["d:std.resources.Clock".to_string()],
        "the helper carries what its callee reaches"
    );
    assert_eq!(
        reached_keys_of("setsw.reachtop", "reach_top"),
        vec!["d:std.resources.Clock".to_string()],
        "the top carries the reach through the helper, under the key the declaring item minted"
    );
    let top = row_in(&graph.item_registry, "setsw.reachtop", "reach_top");
    assert!(
        top.resource_requirements.is_empty(),
        "the reach does not enter the declared field: {:?}",
        top.resource_requirements
            .iter()
            .map(|rr| rr.binding_name.clone())
            .collect::<Vec<String>>()
    );
}

#[test]
fn a_parameter_default_effect_reaches_the_purity_row_not_service_names() {
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "std/resources.dag",
            "module std.resources\nresource Clock {\n  kind: Observation\n  mode: Read\n  acquire {}\n  release {}\n}\n",
        ),
        source(
            "setsw/defleaf.dag",
            "module setsw.defleaf\nfn reach_leaf(tag: String) -> String\n  uses clk: std.resources.Clock\n{ tag }\n",
        ),
        source(
            "setsw/defhelper.dag",
            "module setsw.defhelper\nimport setsw.defleaf { reach_leaf }\nservice setsw.Probe {\n  operation Ping {\n    input { tag: String }\n    output { line: String from \"stdout\" }\n    readonly\n    transport shell { argv: [\"echo\", \"{tag}\"] }\n    exit {\n      0 => Unit\n    }\n  }\n}\nfn helper(\n  tag: String = setsw.Probe.Ping(tag: \"d\").line,\n  seed: String = reach_leaf(\"s\")\n) -> String { tag }\n",
        ),
        source(
            "setsw/deftop.dag",
            "module setsw.deftop\nimport setsw.defhelper { helper }\nfn top() -> String { helper(tag: \"t\", seed: \"u\") }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the four-source closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    let services_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .service_names
            .iter()
            .cloned()
            .collect()
    };
    assert_eq!(
        services_of("setsw.defhelper", "helper"),
        Vec::<String>::new(),
        "service_names keeps main's meaning: a service reached only through a parameter default \
         never enters it, so no emission decision -- async prefix, service parameters, the \
         effectful self-recursion and generic walls -- can be reached by a default"
    );
    assert_eq!(
        reached_keys_of("setsw.defhelper", "helper"),
        vec![
            "s:n:setsw.Probe".to_string(),
            "d:std.resources.Clock".to_string()
        ],
        "the purity reach carries BOTH effects the helper reaches only through parameter defaults"
    );
    assert_eq!(
        services_of("setsw.deftop", "top"),
        Vec::<String>::new(),
        "the caller's service_names stay body-only too: it passes both arguments and emits \
         nothing that needs the service"
    );
    assert_eq!(
        reached_keys_of("setsw.deftop", "top"),
        vec![
            "s:n:setsw.Probe".to_string(),
            "d:std.resources.Clock".to_string()
        ],
        "the caller inherits the whole reach from the helper's defaults even though it passes both arguments"
    );
    let top = row_in(&graph.item_registry, "setsw.deftop", "top");
    assert!(
        top.resource_requirements.is_empty(),
        "a default's reach does not enter the declared field: {:?}",
        top.resource_requirements
            .iter()
            .map(|rr| rr.binding_name.clone())
            .collect::<Vec<String>>()
    );
}
