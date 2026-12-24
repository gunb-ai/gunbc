// One control over the production route: three real .dag modules go through compile_to_resolved,
// and the top's row is read back from the registry the pass publishes. Run with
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

fn row_in(graph_registry: &im::HashMap<String, Rc<ItemInfo>>, module: &str) -> Rc<ItemInfo> {
    let mut rows = graph_registry
        .values()
        .filter(|info| info.module_name == module)
        .peekable();
    match rows.next() {
        Some(info) => info.clone(),
        None => panic!("no published row for module '{module}'"),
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
    let reached_keys_of = |module: &str| -> Vec<String> {
        row_in(&graph.item_registry, module)
            .reached_resources
            .iter()
            .map(|entry| entry.key.clone())
            .collect()
    };
    assert_eq!(
        reached_keys_of("setsw.reachleaf"),
        vec!["d:std.resources.Clock".to_string()],
        "the leaf that declares the use carries its own reach, keyed by the resource declaration"
    );
    assert_eq!(
        reached_keys_of("setsw.reachmid"),
        vec!["d:std.resources.Clock".to_string()],
        "the helper carries what its callee reaches"
    );
    assert_eq!(
        reached_keys_of("setsw.reachtop"),
        vec!["d:std.resources.Clock".to_string()],
        "the top carries the reach through the helper, under the key the declaring item minted"
    );
    let top = row_in(&graph.item_registry, "setsw.reachtop");
    assert!(
        top.resource_requirements.is_empty(),
        "the reach does not enter the declared field: {:?}",
        top.resource_requirements
            .iter()
            .map(|rr| rr.binding_name.clone())
            .collect::<Vec<String>>()
    );
}
