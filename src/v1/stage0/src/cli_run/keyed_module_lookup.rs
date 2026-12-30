//! Resolve the source of an imported module in root order. Governed roots use
//! the declared layout, including the derived rosters. A custom root has no
//! layout, so its declarations are indexed once. Keep distinct files even when
//! they declare the same module, and select the first for the import.
//!
//! Seed-growth receipt: `gunbc.keyed_module_lookup_seed_growth`
//! `keyed_module_lookup_seed_growth_justification`.

use super::demand_acquire::{
    custom_root_module_census, read_governed_layout_module, source_root_is_governed_layout,
};
use super::{anchor_source_root, refuse_module_index, ModuleIndexRefusal};
use crate::module_path_index::{parse_module_binding, ModuleBindingOutcome};
use crate::v1_compiler_compile::SourceFile;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;

type CustomRootCensus = HashMap<String, Rc<SourceFile>>;

thread_local! {
    /// One walk per custom root per process: its modules by declared name. A root's contents are
    /// fixed for the process (the same assumption `MODULE_PATH_INDEX_CACHE` makes).
    static CUSTOM_ROOT_CENSUS: RefCell<HashMap<String, Rc<CustomRootCensus>>> =
        RefCell::new(HashMap::new());
}

/// Canonical roots, identical roots collapsed, order kept (root order is the index's precedence).
pub(crate) fn canonical_pool_roots(pool_roots: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for root in pool_roots {
        let anchored = anchor_source_root(root);
        if !out.contains(&anchored) {
            out.push(anchored);
        }
    }
    out
}

fn custom_root_census_for(root: &str) -> Rc<CustomRootCensus> {
    if let Some(hit) = CUSTOM_ROOT_CENSUS.with(|c| c.borrow().get(root).cloned()) {
        return hit;
    }
    let census = match custom_root_module_census(&[root.to_string()]) {
        Ok(census) => census,
        // The index refuses a module declared in two files of one root; the same refusal, same exit.
        Err(cause) => {
            refuse_module_index(&[ModuleIndexRefusal::RootUnreadable {
                path: root.to_string(),
                reason: cause,
            }]);
            unreachable!("refuse_module_index exits on a nonempty refusal set")
        }
    };
    let census = Rc::new(census);
    CUSTOM_ROOT_CENSUS.with(|c| c.borrow_mut().insert(root.to_string(), census.clone()));
    census
}

/// Every distinct file declaring `module` under `pool_roots`, in root order. `path` is the
/// module-index key spelling (`module_index_path_key`), `content` the bytes read.
pub(crate) fn keyed_module_sources(pool_roots: &[String], module: &str) -> Vec<Rc<SourceFile>> {
    let roots = canonical_pool_roots(pool_roots);
    let mut found: Vec<Rc<SourceFile>> = Vec::new();
    let mut push = |src: Rc<SourceFile>| {
        if !found.iter().any(|f| f.path == src.path) {
            found.push(src);
        }
    };
    for root in &roots {
        if source_root_is_governed_layout(root) {
            let source = read_governed_layout_module(std::slice::from_ref(root), module)
                .unwrap_or_else(|cause| {
                    refuse_unreadable(root, cause);
                    unreachable!("refuse_module_index exits on a nonempty refusal set")
                });
            if let Some(source) = source {
                push(source);
            }
        } else if let Some(src) = custom_root_census_for(root).get(module) {
            push(src.clone());
        }
    }
    found
}

fn refuse_unreadable(root: &str, cause: String) {
    refuse_module_index(&[ModuleIndexRefusal::RootUnreadable {
        path: root.to_string(),
        reason: cause,
    }]);
}

/// The module-index row for `module`: the first root's copy (primary precedence), as
/// `try_build_module_path_index_uncached` answers. The located file's head is parsed as the index
/// parses it, so a file that would have refused the whole index refuses here too.
pub(crate) fn keyed_module_path(pool_roots: &[String], module: &str) -> Option<String> {
    let first = keyed_module_sources(pool_roots, module)
        .into_iter()
        .next()?;
    match parse_module_binding(Path::new(&first.path), &first.content) {
        Ok(ModuleBindingOutcome::Bound(_)) => {}
        Ok(_) => return None,
        Err(refusal) => {
            refuse_module_index(&[ModuleIndexRefusal::Unparseable(refusal)]);
            unreachable!("refuse_module_index exits on a nonempty refusal set")
        }
    }
    Some(first.path.clone())
}

#[cfg(test)]
mod tests {
    use super::{keyed_module_path, keyed_module_sources};
    use std::fs;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE: AtomicUsize = AtomicUsize::new(0);

    fn fixture_root(tag: &str, files: &[(&str, &str)]) -> String {
        let dir = super::super::workspace_root().join("target").join(format!(
            "gunbc-keyed-{tag}-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("fixture dir");
        for (name, body) in files {
            fs::write(dir.join(name), body).unwrap();
        }
        dir.to_string_lossy().into_owned()
    }

    const SHADOWED: &str = "module test.keyed.shadowed\n\nfn probe() -> Bool { true }\n";
    const SHADOW_COPY: &str = "module test.keyed.shadowed\n\nfn probe() -> Bool { false }\n";

    /// A governed root and a custom root that both hold a module: both copies are reported, and the
    /// primary fact is the FIRST ROOT's whichever kind it is (root order, not kind, decides).
    #[test]
    fn governed_and_custom_copies_follow_root_order() {
        let custom = fixture_root(
            "gc",
            &[(
                "algebra_copy.dag",
                "module std.algebra\n\nfn probe() -> Bool { true }\n",
            )],
        );
        let governed = "dag".to_string();
        let gov_first = keyed_module_sources(&[governed.clone(), custom.clone()], "std.algebra");
        assert_eq!(
            gov_first.len(),
            2,
            "both copies: {:?}",
            gov_first.iter().map(|f| &f.path).collect::<Vec<_>>()
        );
        assert!(
            gov_first[0].path.ends_with("dag/std/algebra.dag"),
            "{}",
            gov_first[0].path
        );
        let custom_first = keyed_module_sources(&[custom.clone(), governed], "std.algebra");
        assert_eq!(custom_first.len(), 2);
        assert!(
            custom_first[0].path.contains("-gc-"),
            "{}",
            custom_first[0].path
        );
    }

    #[test]
    fn module_under_two_roots_yields_both_sources_and_the_first_path() {
        let r1 = fixture_root("a1", &[("shadowed.dag", SHADOWED)]);
        let r2 = fixture_root("a2", &[("shadow_copy.dag", SHADOW_COPY)]);
        let roots = [r1, r2];
        let rows = keyed_module_sources(&roots, "test.keyed.shadowed");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].content, SHADOWED);
        assert_eq!(rows[1].content, SHADOW_COPY);
        let fact = keyed_module_path(&roots, "test.keyed.shadowed").expect("declared");
        assert_eq!(fact, rows[0].path);
    }

    #[test]
    fn module_only_under_the_second_root_resolves_there() {
        let r1 = fixture_root(
            "b1",
            &[(
                "other.dag",
                "module test.keyed.other\n\nfn x() -> Bool { true }\n",
            )],
        );
        let r2 = fixture_root(
            "b2",
            &[(
                "only.dag",
                "module test.keyed.only\n\nfn y() -> Bool { true }\n",
            )],
        );
        let roots = [r1, r2.clone()];
        let fact = keyed_module_path(&roots, "test.keyed.only").expect("declared");
        assert!(fact.contains("-b2-"), "{fact}");
    }

    #[test]
    fn module_declared_nowhere_is_absent() {
        let r1 = fixture_root(
            "c1",
            &[("x.dag", "module test.keyed.x\n\nfn x() -> Bool { true }\n")],
        );
        let roots = [r1];
        assert!(keyed_module_path(&roots, "test.keyed.nowhere").is_none());
        assert!(keyed_module_path(&roots, "").is_none());
    }

    #[test]
    fn the_same_root_twice_fabricates_no_ambiguity() {
        let r1 = fixture_root("d1", &[("shadowed.dag", SHADOWED)]);
        let roots = [r1.clone(), r1.clone(), format!("{r1}/")];
        assert_eq!(keyed_module_sources(&roots, "test.keyed.shadowed").len(), 1);
    }

    #[test]
    #[ignore = "builds the whole-pool index as the oracle"]
    fn keyed_reads_equal_the_whole_pool_index() {
        let roots = ["dag".to_string(), "src/v2".to_string()];
        let abs = super::super::pool_roots_abs(&roots);
        let index = super::super::build_module_path_index(&abs);
        assert!(
            index.len() > 9000,
            "corpus unexpectedly small: {}",
            index.len()
        );
        let mut bad: Vec<String> = Vec::new();
        for (module, path) in &index {
            if keyed_module_path(&roots, module).as_deref() != Some(path.as_str()) {
                bad.push(format!(
                    "{module}: index {path} keyed {:?}",
                    keyed_module_path(&roots, module)
                ));
            }
        }
        assert!(
            bad.is_empty(),
            "keyed fact != index row for {} modules: {:?}",
            bad.len(),
            &bad[..bad.len().min(5)]
        );
    }

    const PROBE_MODULE: &str = "keyed_probe_root.probe";
    const PROBE_PARSES: &str =
        "module keyed_probe_root.probe\n\nfn probe_authority() -> Bool { true }\n";
    /// Same module head, so the custom-root census indexes it and the key locates it — and then a
    /// stray `)` opens an item the grammar has no shape for. This is the file the read used to
    /// contribute nothing for.
    const PROBE_UNREADABLE: &str =
        "module keyed_probe_root.probe\n\nfn probe_authority() -> Bool { true }\n) stray\n";
    #[test]
    fn the_keyed_source_carries_a_located_parse_refusal() {
        let root = fixture_root("unreadable", &[("probe.dag", PROBE_UNREADABLE)]);
        let sources = keyed_module_sources(&[root], PROBE_MODULE);
        assert_eq!(sources.len(), 1);
        let file = &sources[0];
        let refusal = super::parse_module_binding(super::Path::new(&file.path), &file.content)
            .err()
            .expect("the malformed file must refuse");
        assert!(refusal.source_path.ends_with("probe.dag"));
        assert!(refusal.rendered().contains("probe.dag"));
    }

    #[test]
    fn a_readable_derived_file_answers_its_path() {
        let root = fixture_root("readable", &[("probe.dag", PROBE_PARSES)]);
        let path = keyed_module_path(&[root], PROBE_MODULE).expect("declared");
        assert!(path.ends_with("probe.dag"));
    }

    #[test]
    fn a_single_segment_module_under_a_custom_root_keeps_its_fact() {
        let root = fixture_root(
            "solo-segment",
            &[(
                "solo.dag",
                "module keyed_probe_solo\n\nfn probe_authority() -> Bool { true }\n",
            )],
        );
        let path =
            keyed_module_path(&["dag".to_string(), root], "keyed_probe_solo").expect("custom root");
        assert!(path.ends_with("solo.dag"));
    }
}
