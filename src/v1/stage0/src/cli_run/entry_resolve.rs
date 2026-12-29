// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 31 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 10
    clippy::doc_lazy_continuation,  // 2
    clippy::items_after_test_module,  // 1
    clippy::redundant_closure,  // 1
    clippy::type_complexity,  // 8
    dead_code,  // 9
)]
// cli_run.rs is this module's PARENT, and an `#![allow]` there reaches every module
// under it -- the same cascade this commit removed at the crate root, one level down.
// These are the names its roster carries that this module does not trip, restored to
// warn so `-D warnings` still judges them here. A name moves from this list to the
// allow list above only with a counted site, never silently.
#![warn(
    unused_imports,
    clippy::assertions_on_constants,
    clippy::clone_on_copy,
    clippy::cloned_ref_to_slice_refs,
    clippy::collapsible_str_replace,
    clippy::empty_line_after_doc_comments,
    clippy::enum_variant_names,
    clippy::iter_kv_map,
    clippy::manual_is_multiple_of,
    clippy::manual_strip,
    clippy::map_identity,
    clippy::missing_const_for_thread_local,
    clippy::needless_borrow,
    clippy::needless_lifetimes,
    clippy::only_used_in_recursion,
    clippy::ptr_arg,
    clippy::single_char_add_str,
    clippy::too_many_arguments,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    unused_mut
)]

use super::*;
use crate::v1_compiler_compile;
use crate::v1_compiler_parse;
use crate::v1_compiler_tokenize;
use crate::v1_std_core::{
    diagnostic_to_message, diagnostic_to_span, is_interpreter_blocking_diagnostic, NewlineIndex,
    Node,
};
use im::HashMap;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::rc::Rc;
#[cfg(test)]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(test)]
use std::sync::Mutex;

pub fn build_module_path_index(source_roots: &[String]) -> HashMap<String, String> {
    // STEP 0 (census cost): a hit still deep-clones the corpus index; count the materialization.
    crate::cli_run::CENSUS_COST_INDEX_CLONES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    with_module_path_index(source_roots, |index| {
        crate::cli_run::CENSUS_COST_INDEX_CLONED_ENTRIES
            .fetch_add(index.len() as u64, std::sync::atomic::Ordering::Relaxed);
        index.clone()
    })
}

/// THE CACHED MODULE-PATH INDEX, BORROWED. A keyed question -- is this module declared, where does
/// it live -- reads one entry, so it must not pay a copy of every entry to ask. `build_module_path_index`
/// hands its caller an owned index and therefore clones the cached one on every call; a keyed read
/// made once per visited module or per edge target turned that into corpus-sized work per step.
/// This is the same cache, lent for the duration of `f`.
pub fn with_module_path_index<R>(
    source_roots: &[String],
    f: impl FnOnce(&HashMap<String, String>) -> R,
) -> R {
    let key = source_roots
        .iter()
        .map(|r| anchor_source_root(r))
        .collect::<Vec<_>>()
        .join("\u{1f}");
    if let Err(refusals) = fill_module_path_index_cache(source_roots, &key) {
        refuse_module_index(&refusals);
    }
    MODULE_PATH_INDEX_CACHE.with(|cache| {
        let cache = cache.borrow();
        f(cache.get(&key).expect("module path index inserted above"))
    })
}

fn fill_module_path_index_cache(
    source_roots: &[String],
    key: &str,
) -> Result<(), Vec<ModuleIndexRefusal>> {
    if MODULE_PATH_INDEX_CACHE.with(|cache| cache.borrow().contains_key(key)) {
        return Ok(());
    }
    let index = try_build_module_path_index_uncached(source_roots)?;
    MODULE_PATH_INDEX_CACHE.with(|cache| cache.borrow_mut().insert(key.to_string(), index));
    Ok(())
}

/// The index build WITHOUT the fatal wrapper: a refusal comes back as located values instead of
/// reaching `refuse_module_index`, so a consumer that must account for its acquisition -- the
/// review census -- can contain the refusal before the process boundary. `build_module_path_index`
/// and its cached fatal route keep their exact behavior for every other caller.
pub(crate) fn try_build_module_path_index(
    source_roots: &[String],
) -> Result<HashMap<String, String>, Vec<ModuleIndexRefusal>> {
    try_build_module_path_index_uncached(source_roots)
}

fn try_build_module_path_index_uncached(
    source_roots: &[String],
) -> Result<HashMap<String, String>, Vec<ModuleIndexRefusal>> {
    let mut index: HashMap<String, String> = HashMap::new();
    let mut collisions: Vec<ModuleIndexRefusal> = Vec::new();
    let mut refusals = for_each_parsed_module_binding(source_roots, |root_idx, path, binding| {
        let rel = module_index_path_key(path);
        if let Some(existing) = index.get(&binding.module_path) {
            if existing == &rel || same_canonical_file(existing, &rel) {
                return;
            }
            if root_idx > 0 {
                // Primary-precedence multi-root: root[0] owns overlapping module paths;
                // later roots contribute only absent modules (build_module_index_primary_precedence).
                return;
            }
        }
        match index.get(&binding.module_path) {
            // Same name, a different file, in the primary root: one module, two authorities.
            Some(existing) => collisions.push(ModuleIndexRefusal::ModuleCollision {
                path: rel,
                other: existing.clone(),
            }),
            None => {
                index.insert(binding.module_path.clone(), rel);
            }
        }
    });
    refusals.extend(collisions);
    if refusals.is_empty() {
        Ok(index)
    } else {
        Err(refusals)
    }
}

#[cfg(test)]
pub fn build_module_path_index_from_witness_roots() -> HashMap<String, String> {
    build_module_path_index(&default_source_roots())
}

/// The CLI boundary for the module-index-build refusal: print the located refusal and exit 1.
/// The library build path (`try_build_module_index`, `try_build_module_index_primary_precedence`)
/// only returns the refusal; the infallible consumers call this, never a unit-test path.
pub(crate) fn refuse_module_index_build(refusal: &str) -> ! {
    eprintln!("module index refused: {refusal}");
    std::process::exit(1)
}

fn file_key_in_workspace(workspace: &Path, rel: &str) -> String {
    normalize_repo_path(&module_index_path_key(&workspace.join(rel)))
}

/// The Class B gate skip-set: seed entries plus every module the one closure
/// authority (`extend_sources_to_both_closure_fixpoint`) reaches from them —
/// import edges, qualified references, and bare references, to a joint fixpoint.
///
/// WHY NOT THE IMPORT EDGES ALONE (gunbc.design_argument::single_authority, gunbc.design_argument::earliest_unjustified_boundary). This walker used to stop at
/// `import` lines, a second closure rule beside the one the gate, the witness
/// loader and regen share. An `import` line, a qualified reference and a bare
/// reference are the same dependency edge, so the import-only walk was not a
/// narrower closure but a blind one: a Class B entry whose imports reached a
/// module that names a provider only by reference would omit that provider from
/// the skip set, and a change to the provider would skip the gate.
///
/// Seeds are the declared entries only. The authority already follows import
/// lines (via `module_paths_of_references` / `ref_out`); a second BFS here would
/// be the fork this function exists to delete (review 76991).
pub(crate) fn import_closure_dag_files(
    workspace: &Path,
    source_roots: &[PathBuf],
    seed_entries: &[&str],
) -> Result<HashSet<String>, String> {
    let mut seeds: Vec<Rc<v1_compiler_compile::SourceFile>> = Vec::new();
    for rel in seed_entries {
        let path = workspace.join(rel);
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("read declared Class B gate entry {rel}: {e}"))?;
        let key = file_key_in_workspace(workspace, rel);
        seeds.push(Rc::new(v1_compiler_compile::SourceFile {
            path: key,
            content,
        }));
    }
    let root_strings: Vec<String> = source_roots
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    let closed = resolve_seeded_compile_closure(seeds, &root_strings)?;
    Ok(closed
        .into_iter()
        .map(|source| normalize_repo_path(&module_index_path_key(Path::new(&source.path))))
        .collect())
}

/// Compile-subject closure of caller-supplied seed sources over an explicit pool.
///
/// `compiler_tests` `resolve_source_closure` used to BFS `import` lines from the seed
/// pairs. Same class as #13437 / #13464: a provider reached only by reference was omitted.
/// This is not a second walker — it calls `extend_sources_to_both_closure_fixpoint`, and
/// `resolve_virtual_entry_compile_closure` is this function over one seed.
///
/// SEED DELTA: production `resolve_source_closure` lost its import-line BFS. Net production
/// seed is this wrapper; its controls are `virtual_entry_compile_closure_controls`, which
/// reach it through the one-seed form.
pub fn resolve_seeded_compile_closure(
    seeds: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pool_roots: &[String],
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    DemandAcquisition::for_entry(pool_roots, demand_acquire::CustomRootDuplicate::Refuse)?
        .seeded_closure(seeds)
}

/// Compile-subject closure of an in-memory (or on-disk) entry over an explicit pool:
/// the entry plus every module the one closure authority reaches from it.
///
/// The tests helper `resolve_imports_transitively_with_source_roots` used to stop at
/// authored `import` lines. That is the same class as #13437 / #13464: a provider
/// reached only by qualified or bare reference was omitted. This function is not a
/// second walker — it seeds the entry and calls `extend_sources_to_both_closure_fixpoint`.
///
/// SEED DELTA (ctrl hand-Rust receipt): production `resolve_imports_transitively_with_source_roots`
/// lost its own import-line BFS (that body is gone). Net production seed is this wrapper.
/// `virtual_entry_compile_closure_controls` is `#[cfg(test)]` only, including the import-only
/// mutant `import_only_virtual_entry_closure` — not a second production walker.
pub fn resolve_virtual_entry_compile_closure(
    entry_path: &str,
    entry_content: &str,
    pool_roots: &[String],
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let seed = Rc::new(v1_compiler_compile::SourceFile {
        path: entry_path.to_string(),
        content: entry_content.to_string(),
    });
    resolve_seeded_compile_closure(vec![seed], pool_roots)
}

#[cfg(test)]
mod import_closure_dag_files_controls {
    use super::*;

    const ENTRY: &str = "entry.dag";
    const MID: &str = "mid.dag";
    const PROVIDER: &str = "provider.dag";
    const BROKEN: &str = "broken.dag";

    const ENTRY_SRC: &str = "module class.b.closure.entry\n\
import class.b.closure.mid { mid_ok }\n\
fn use_mid() -> Int { mid_ok() }\n";

    const MID_SRC: &str = "module class.b.closure.mid\n\
fn mid_ok() -> Int { 1 }\n\
fn uses_provider() -> class.b.closure.provider.ProviderToken {\n\
  class.b.closure.provider.ProviderToken { n: 1 }\n\
}\n";

    const PROVIDER_SRC: &str = "module class.b.closure.provider\n\
type ProviderToken {\n\
  n: Int\n\
}\n";

    const BROKEN_SRC: &str = "module class.b.closure.broken\n\
import class.b.closure.mid { mid_ok }\n\
fn broken() -> Int { no_such_function_anywhere() }\n";

    fn fixture_tree() -> PathBuf {
        let dir = process_workspace_root().join("target").join(format!(
            "import_closure_dag_files_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(ENTRY), ENTRY_SRC).unwrap();
        std::fs::write(dir.join(MID), MID_SRC).unwrap();
        std::fs::write(dir.join(PROVIDER), PROVIDER_SRC).unwrap();
        std::fs::write(dir.join(BROKEN), BROKEN_SRC).unwrap();
        dir
    }

    fn provider_key(dir: &Path) -> String {
        file_key_in_workspace(dir, PROVIDER)
    }

    /// Import-line BFS only. THE MUTANT: a provider reached only by reference is
    /// not a member of this set. Not compiled into production (gunbc.design_argument::single_authority, gunbc.design_argument::consumption).
    fn import_only_closure_dag_files(
        workspace: &Path,
        source_roots: &[PathBuf],
        seed_entries: &[&str],
    ) -> Result<HashSet<String>, String> {
        let index = dag_module_index(source_roots)?;
        let mut seen: HashSet<String> = HashSet::new();
        let mut queue: Vec<String> = Vec::new();
        for rel in seed_entries {
            let path = workspace.join(rel);
            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("read declared Class B gate entry {rel}: {e}"))?;
            seen.insert(file_key_in_workspace(workspace, rel));
            queue.push(content);
        }
        while let Some(content) = queue.pop() {
            for module_path in extract_import_paths(&content) {
                let Some(candidates) = index.get(&module_path) else {
                    continue;
                };
                for source in candidates {
                    let path = source.path();
                    let rel = normalize_repo_path(&module_index_path_key(path));
                    if !seen.insert(rel) {
                        continue;
                    }
                    let file_content = source
                        .read()
                        .map_err(|e| format!("read imported module {}: {e}", path.display()))?;
                    queue.push(file_content);
                }
            }
        }
        Ok(seen)
    }

    /// RED: an entry whose provider is reached only by qualified reference is closed.
    #[test]
    fn a_provider_reached_only_by_reference_is_closed() {
        let dir = fixture_tree();
        let roots = [dir.clone()];
        let closed = import_closure_dag_files(&dir, &roots, &[ENTRY]).expect("closure");
        let provider = provider_key(&dir);
        assert!(
            closed.contains(&provider),
            "provider {provider} missing from closed set {closed:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Mutant: the import-only walk fails that RED.
    #[test]
    fn import_only_mutant_omits_the_reference_only_provider() {
        let dir = fixture_tree();
        let roots = [dir.clone()];
        let mutant = import_only_closure_dag_files(&dir, &roots, &[ENTRY]).expect("mutant");
        let provider = provider_key(&dir);
        assert!(
            !mutant.contains(&provider),
            "the import-only mutant must omit {provider}; got {mutant:?}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Positive control: a real error in the entry's own closure still refuses.
    #[test]
    fn a_real_error_in_the_entry_closure_still_refuses() {
        let dir = fixture_tree();
        let roots = [dir.clone()];
        let closed = import_closure_dag_files(&dir, &roots, &[BROKEN]).expect("closure");
        let provider = provider_key(&dir);
        assert!(
            closed.contains(&provider),
            "the broken entry must still close the reference-only provider"
        );
        let sources: Vec<Rc<v1_compiler_compile::SourceFile>> = closed
            .iter()
            .map(|rel| {
                let path = if Path::new(rel).is_absolute() {
                    PathBuf::from(rel)
                } else {
                    process_workspace_root().join(rel)
                };
                Rc::new(v1_compiler_compile::SourceFile {
                    path: rel.clone(),
                    content: std::fs::read_to_string(&path)
                        .unwrap_or_else(|e| panic!("read closed member {}: {e}", path.display())),
                })
            })
            .collect();
        let refusal = resolved_graph_from_sources(sources)
            .expect_err("a call to a function nothing declares must refuse");
        assert!(
            refusal.contains("no_such_function_anywhere")
                || refusal.contains("not found")
                || refusal.contains("blocking_diagnostics"),
            "refusal must name the real error, got: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod virtual_entry_compile_closure_controls {
    use super::*;

    const ENTRY: &str = "entry.dag";
    const MID: &str = "mid.dag";
    const PROVIDER: &str = "provider.dag";
    const BROKEN: &str = "broken.dag";

    const ENTRY_SRC: &str = "module virtual.entry.closure.entry\n\
import virtual.entry.closure.mid { mid_ok }\n\
fn use_mid() -> Int { mid_ok() }\n";

    const MID_SRC: &str = "module virtual.entry.closure.mid\n\
fn mid_ok() -> Int { 1 }\n\
fn uses_provider() -> virtual.entry.closure.provider.ProviderToken {\n\
  virtual.entry.closure.provider.ProviderToken { n: 1 }\n\
}\n";

    const PROVIDER_SRC: &str = "module virtual.entry.closure.provider\n\
type ProviderToken {\n\
  n: Int\n\
}\n";

    const BROKEN_SRC: &str = "module virtual.entry.closure.broken\n\
import virtual.entry.closure.mid { mid_ok }\n\
fn broken() -> Int { no_such_function_anywhere() }\n";

    fn fixture_tree() -> PathBuf {
        let dir = process_workspace_root().join("target").join(format!(
            "virtual_entry_compile_closure_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join(ENTRY), ENTRY_SRC).unwrap();
        std::fs::write(dir.join(MID), MID_SRC).unwrap();
        std::fs::write(dir.join(PROVIDER), PROVIDER_SRC).unwrap();
        std::fs::write(dir.join(BROKEN), BROKEN_SRC).unwrap();
        dir
    }

    #[test]
    fn a_supplied_seed_owns_its_module_when_an_import_reaches_it_again() {
        let dir = fixture_tree();
        let virtual_body =
            "module virtual.entry.closure.provider\nfn virtual_only() -> Int { 5 }\n";
        let seeds = vec![
            Rc::new(v1_compiler_compile::SourceFile {
                path: dir.join(MID).display().to_string(),
                content: MID_SRC.into(),
            }),
            Rc::new(v1_compiler_compile::SourceFile {
                path: "virtual-provider.dag".into(),
                content: virtual_body.into(),
            }),
        ];
        let roots = [dir.display().to_string()];
        let sources = resolve_seeded_compile_closure(seeds, &roots).unwrap();
        let providers: Vec<_> = sources
            .iter()
            .filter(|s| {
                extract_module_path(&s.content).as_deref() == Some("virtual.entry.closure.provider")
            })
            .collect();
        assert_eq!(providers.len(), 1);
        assert_eq!(providers[0].path, "virtual-provider.dag");
        assert_eq!(providers[0].content, virtual_body);
        std::fs::remove_dir_all(dir).unwrap();
    }

    fn provider_in(sources: &[Rc<v1_compiler_compile::SourceFile>]) -> bool {
        sources.iter().any(|s| {
            s.content.contains("module virtual.entry.closure.provider")
                || Path::new(&s.path)
                    .file_name()
                    .is_some_and(|n| n == PROVIDER)
        })
    }

    /// Import-line BFS only. THE MUTANT: a provider reached only by reference is
    /// not a member. Not compiled into production (gunbc.design_argument::single_authority, gunbc.design_argument::consumption).
    fn import_only_virtual_entry_closure(
        workspace: &Path,
        source_roots: &[PathBuf],
        entry_rel: &str,
        entry_content: &str,
    ) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
        let index = dag_module_index(source_roots)?;
        let mut seen: HashMap<String, Rc<v1_compiler_compile::SourceFile>> = HashMap::new();
        let mut queue: Vec<String> = vec![entry_content.to_string()];
        seen.insert(
            entry_rel.to_string(),
            Rc::new(v1_compiler_compile::SourceFile {
                path: file_key_in_workspace(workspace, entry_rel),
                content: entry_content.to_string(),
            }),
        );
        while let Some(content) = queue.pop() {
            for module_path in extract_import_paths(&content) {
                let Some(candidates) = index.get(&module_path) else {
                    continue;
                };
                for source in candidates {
                    let path = source.path();
                    let rel = normalize_repo_path(&module_index_path_key(path));
                    if seen.contains_key(&rel) {
                        continue;
                    }
                    let file_content = source
                        .read()
                        .map_err(|e| format!("read imported module {}: {e}", path.display()))?;
                    seen.insert(
                        rel.clone(),
                        Rc::new(v1_compiler_compile::SourceFile {
                            path: rel,
                            content: file_content.clone(),
                        }),
                    );
                    queue.push(file_content);
                }
            }
        }
        Ok(seen.into_iter().map(|(_, v)| v).collect())
    }

    #[test]
    fn a_provider_reached_only_by_reference_is_closed() {
        let dir = fixture_tree();
        let roots = [dir.to_string_lossy().into_owned()];
        let closed =
            resolve_virtual_entry_compile_closure(ENTRY, ENTRY_SRC, &roots).expect("closure");
        assert!(
            provider_in(&closed),
            "provider missing from closed set {:?}",
            closed.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_only_mutant_omits_the_reference_only_provider() {
        let dir = fixture_tree();
        let roots = [dir.clone()];
        let mutant =
            import_only_virtual_entry_closure(&dir, &roots, ENTRY, ENTRY_SRC).expect("mutant");
        assert!(
            !provider_in(&mutant),
            "the import-only mutant must omit the provider; got {:?}",
            mutant.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_real_error_in_the_entry_closure_still_refuses() {
        let dir = fixture_tree();
        let roots = [dir.to_string_lossy().into_owned()];
        let closed =
            resolve_virtual_entry_compile_closure(BROKEN, BROKEN_SRC, &roots).expect("closure");
        assert!(
            provider_in(&closed),
            "the broken entry must still close the reference-only provider"
        );
        let refusal = resolved_graph_from_sources(closed)
            .expect_err("a call to a function nothing declares must refuse");
        assert!(
            refusal.contains("no_such_function_anywhere")
                || refusal.contains("not found")
                || refusal.contains("blocking_diagnostics"),
            "refusal must name the real error, got: {refusal}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Normalize `source_roots` to the workspace-relative form `import_resolution_facts` /
/// `module_declaration_facts` expect when invoked from `.dag` (`witness_layer_roots` style).
pub(crate) fn pool_roots_for_module_graph_closure(source_roots: &[String]) -> Vec<String> {
    source_roots
        .iter()
        .map(|r| {
            let p = Path::new(r);
            if p.is_absolute() {
                repo_relative_path_normalized(p)
            } else {
                r.replace('\\', "/")
            }
        })
        .collect()
}

pub(crate) fn path_to_source_lookup(
    index: &ModuleSourceIndex,
) -> HashMap<String, Rc<v1_compiler_compile::SourceFile>> {
    let mut out = HashMap::new();
    for sf in index.values() {
        let rel = workspace_relative_repo_path(&sf.path);
        out.insert(rel, sf.clone());
        out.insert(sf.path.clone(), sf.clone());
    }
    out
}

pub(super) fn build_import_adjacency<'a>(
    declarations: impl IntoIterator<Item = (&'a str, &'a str)>,
    imports: impl IntoIterator<Item = (&'a str, &'a str)>,
    read_refusals: Vec<(String, String)>,
) -> ModuleGraphFactsLive {
    let mut module_to_path = std::collections::HashMap::new();
    let mut declared_paths = HashSet::new();
    for (module, path) in declarations {
        let path = workspace_relative_repo_path(path);
        declared_paths.insert(path.clone());
        module_to_path.insert(module, path);
    }

    let mut adjacency: HashMap<String, Vec<String>> = HashMap::new();
    for (path, target) in imports {
        let Some(imported) = module_to_path.get(target) else {
            continue;
        };
        let entry = adjacency
            .entry(workspace_relative_repo_path(path))
            .or_default();
        if !entry.contains(imported) {
            entry.push(imported.clone());
        }
    }
    ModuleGraphFactsLive {
        adjacency,
        declared_paths,
        read_refusals,
    }
}

/// Return the newly reached part of this provider's import closure in path order.
/// A fresh set gives the full closure. Within one traversal a previously reached
/// importer has already contributed every path downstream of it.
pub fn import_closure_from_adjacency(
    entry_path: &str,
    adjacency: &HashMap<String, Vec<String>>,
    reached: &mut HashSet<String>,
) -> Vec<String> {
    let entry_path = workspace_relative_repo_path(entry_path);
    if !reached.insert(entry_path.clone()) {
        return Vec::new();
    }
    let mut paths = vec![entry_path];
    let mut cursor = 0;
    while cursor < paths.len() {
        if let Some(targets) = adjacency.get(&paths[cursor]) {
            for path in targets {
                if reached.insert(path.clone()) {
                    paths.push(path.clone());
                }
            }
        }
        cursor += 1;
    }
    paths.sort();
    paths
}

pub(crate) fn build_module_graph_facts_live_uncached(
    pool_roots: &[String],
) -> ModuleGraphFactsLive {
    #[cfg(test)]
    MODULE_GRAPH_FACTS_BUILD_COUNT.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    const EXCLUDE: &[String] = &[];
    let roots = pool_roots_for_module_graph_closure(pool_roots);
    // FIVE ROWS, EACH NET OF THE OTHERS. The import-edge facts are the module path index's first
    // demander, and that index is the first demander of every pool file's lexing, newline index
    // and heads parse (`pool_acquire`, which records those three as `pool_source_tokenize`,
    // `pool_source_newline_index` and `pool_heads_parse`). So the index is forced here on
    // the key the facts read it under and timed net of the acquisitions it forces, and the facts
    // row is what remains: the walk, the read and the import-line scan.
    let acquired_before = super::pool_acquire::attributed();
    let index_started = std::time::Instant::now();
    with_module_path_index(&pool_roots_abs(&roots), |_| ());
    super::pre_entry_phase::record(
        "module_path_index_build",
        super::pre_entry_phase::index_scale(),
        index_started
            .elapsed()
            .saturating_sub(super::pool_acquire::attributed() - acquired_before),
    );
    let observation = super::pre_entry_phase::timed(
        "graph_facts_import_edges",
        super::pre_entry_phase::index_scale(),
        || import_resolution_facts_with_observation(&roots, &roots, EXCLUDE),
    );
    let nodes = super::pre_entry_phase::timed(
        "graph_facts_module_declarations",
        super::pre_entry_phase::index_scale(),
        || module_declaration_facts(&roots),
    );
    build_import_adjacency(
        nodes
            .iter()
            .map(|node| (node.module.as_str(), node.path.as_str())),
        observation
            .facts
            .iter()
            .map(|edge| (edge.path.as_str(), edge.import_module.as_str())),
        observation.read_refusals,
    )
}

pub fn build_module_graph_facts_live(pool_roots: &[String]) -> ModuleGraphFactsLive {
    let key = pool_roots_for_module_graph_closure(pool_roots).join("\u{1f}");
    MODULE_GRAPH_FACTS_CACHE.with(|cache| {
        if let Some(facts) = cache.borrow().get(&key) {
            return facts.clone();
        }
        let facts = build_module_graph_facts_live_uncached(pool_roots);
        cache.borrow_mut().insert(key, facts.clone());
        facts
    })
}

pub fn import_closure_live_paths_with_facts(
    entry_path: &str,
    facts: &ModuleGraphFactsLive,
) -> Vec<String> {
    import_closure_from_adjacency(entry_path, &facts.adjacency, &mut HashSet::new())
}

pub(crate) fn load_sources_for_entry_with_pool(
    index: &MultiEntryIndex,
    entry_path: &str,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, EntryResolveRefusal> {
    let entry = entry_source_from_index_or_disk(&index.source_files, entry_path)
        .map_err(|message| EntryResolveRefusal::EntryMissing { message })?;
    let sources = resolve_transitively(entry, index)
        .and_then(|imports| extend_sources_to_both_closure_fixpoint(imports, index))
        .map_err(ResolveFailure::from)?;
    Ok(sources)
}

pub fn resolve_entry_graph(
    source_roots: &[String],
    entry_file: &str,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    // Keep the independent whole-pool route for resolver equivalence controls.
    let index = try_process_shared_index(source_roots)?;
    resolve_entry_with_index(&index, entry_file)
}

thread_local! {
    // Whole-population operations share one thread-local index per duplicate policy.

    // TWO SLOTS, ONE PER POOL SEMANTICS, and the pair is what makes the memo safe rather than
    // merely faster. `primary-precedence` (root[0] wins, later roots fill only absent modules)
    // and strict are DIFFERENT POOLS over the same roots: serving one where the other was asked
    // for is a silently divergent resolution, which is the gunbc.design_argument::fail_closed fail-open this cache would
    // otherwise introduce. So precedence is part of the identity of the slot, not a build flag
    // applied to a shared one -- a roots-keyed single slot cannot express the distinction and
    // would answer whichever mode ran first.
    #[allow(clippy::type_complexity)]
    //
    // ONE RESIDENT POOL PER SLOT, REFUSED AT BUILD. The map is keyed by canonical roots so a
    // second demand for the resident roots is a hit, never an eviction and rebuild; a demand for
    // DIFFERENT roots is refused by `try_process_shared_index_for_pool`
    // (`SharedIndexSecondResidentPool`) before anything is walked, so a slot never holds more
    // than one entry. A one-shot reader of another pool (a fixture, the regen round's emitted
    // tree) owns its index instead. `shared_index_residency_control` reads the bound back at
    // the end of the floor and of a regen round as the positive control.
    pub(crate) static PROCESS_RESOLVE_INDEX: RefCell<[BTreeMap<String, Rc<MultiEntryIndex>>; 2]> =
        const { RefCell::new([BTreeMap::new(), BTreeMap::new()]) };
}

/// Canonical spelling for the shared-index roots — both the key AND the build
/// inputs: an absolute root under the workspace normalizes to its repo-relative
/// form, so the executor's CLI `$ROOT/dag` and the plan's declared `dag`
/// (`gunbc.ci.ci_layer_roots` witness_layer_roots) address ONE index. Without this,
/// the compile-clean receipt (armed from CLI roots) and batch-2 discovery (plan
/// roots) keyed two separate typed universes in CI and the gate's warm store was
/// silently replaced before the corpus read it (review 39118 on PR #6783). Order
/// is preserved (primary-precedence pool semantics); a root outside the workspace
/// keeps its spelling — it is genuinely a different pool.
pub(crate) fn canonical_shared_index_roots(source_roots: &[String]) -> Vec<String> {
    source_roots
        .iter()
        .map(|r| {
            let p = Path::new(r);
            if p.is_absolute() {
                try_repo_relative_path_normalized(p).unwrap_or_else(|| r.replace('\\', "/"))
            } else {
                r.replace('\\', "/")
            }
        })
        .collect()
}

#[track_caller]
pub fn process_shared_index_or_refuse(source_roots: &[String]) -> Rc<MultiEntryIndex> {
    match try_process_shared_index(source_roots) {
        Ok(index) => index,
        Err(refusal) => {
            eprintln!("shared index refused: {refusal}");
            std::process::exit(1)
        }
    }
}

#[cfg(test)]
type LivePoolJob = Box<dyn FnOnce() + Send>;

/// The live-pool thread's inbox and handle, `None` while no thread is alive. Senders hold this lock
/// while they send, and every path that ends the thread takes it first, so a claim is never sent to
/// a thread that is already leaving.
#[cfg(test)]
static LIVE_POOL_THREAD: Mutex<
    Option<(
        std::sync::mpsc::Sender<LivePoolJob>,
        std::thread::JoinHandle<()>,
    )>,
> = Mutex::new(None);

/// Set while the live-pool thread runs a claim. A pool built by a thread the claim itself spawned
/// is that claim's business and must not wait on the thread that is running it.
#[cfg(test)]
static LIVE_POOL_BUSY: AtomicBool = AtomicBool::new(false);

/// A LEAK BACKSTOP, not the release. The pool is released by the demand that conflicts with it
/// (`yield_live_pool_before_building_another`). This timer only bounds how long it can outlive its
/// block when no later test builds a pool of its own, so it never decides what a claim answers and
/// the bound does not depend on it for any test that builds one.
#[cfg(test)]
const LIVE_POOL_IDLE_BACKSTOP: std::time::Duration = std::time::Duration::from_secs(10);

#[cfg(test)]
fn spawn_live_pool_thread() -> (
    std::sync::mpsc::Sender<LivePoolJob>,
    std::thread::JoinHandle<()>,
) {
    use std::sync::mpsc::RecvTimeoutError;
    let (tx, rx) = std::sync::mpsc::channel::<LivePoolJob>();
    let handle = std::thread::Builder::new()
        .name("live-pool".to_string())
        // The largest stack any live-pool claim spawned for itself before it ran here.
        .stack_size(64 * 1024 * 1024)
        .spawn(move || {
            loop {
                match rx.recv_timeout(LIVE_POOL_IDLE_BACKSTOP) {
                    Ok(job) => {
                        LIVE_POOL_BUSY.store(true, Ordering::SeqCst);
                        job();
                        LIVE_POOL_BUSY.store(false, Ordering::SeqCst);
                    }
                    Err(RecvTimeoutError::Timeout) => {
                        let mut slot = LIVE_POOL_THREAD
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        if let Ok(job) = rx.try_recv() {
                            drop(slot);
                            LIVE_POOL_BUSY.store(true, Ordering::SeqCst);
                            job();
                            LIVE_POOL_BUSY.store(false, Ordering::SeqCst);
                            continue;
                        }
                        // Detach: nobody joins a thread that leaves on its own.
                        *slot = None;
                        break;
                    }
                    // The inbox was taken by `yield_live_pool_before_building_another`, which joins.
                    Err(RecvTimeoutError::Disconnected) => break,
                }
            }
            // Drop the pool now and hand the freed heap back, rather than leave it for the
            // thread-local destructors after the trim could run.
            reset_process_shared_index_for_test();
            trim_retained_heap();
        })
        .expect("the live-pool thread starts");
    (tx, handle)
}

#[cfg(test)]
thread_local! {
    /// How many whole-pool index builds THIS thread has started. Test-only: every whole-pool build
    /// passes through `yield_live_pool_before_building_another`, so this one counter sees both
    /// builders (`build_multi_entry_index` and the process-shared index), and a test that replays a
    /// production route on its own thread can assert the route builds none.
    static WHOLE_POOL_INDEX_BUILDS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// Whole-pool index builds started on this thread (test-only discriminator).
#[cfg(test)]
pub(crate) fn whole_pool_index_builds_on_this_thread() -> u64 {
    WHOLE_POOL_INDEX_BUILDS.with(|builds| builds.get())
}

/// THE PROCESS HOLDS ONE LIVE WHOLE-POOL INDEX AT A TIME. Called by every whole-pool index build
/// (`try_process_shared_index_for_pool`, `build_multi_entry_index`): before any other thread builds
/// one, the live-pool thread's pool is released -- the thread exits, which drops its index and
/// every thread-local cache built over it, and the freed heap is handed back. This is the release,
/// tied to the demand that conflicts with the pool rather than to a clock (measured under the
/// hosted runner's 12 GiB `memory.max`: the ~5.2 GiB pool held past its block, plus the next test's
/// own index, was OOM-killed at the bound). A claim's own nested builds are exempt: the live-pool
/// thread itself, and any thread a running claim spawned (`LIVE_POOL_BUSY`).
#[cfg(test)]
pub(crate) fn yield_live_pool_before_building_another() {
    WHOLE_POOL_INDEX_BUILDS.with(|builds| builds.set(builds.get() + 1));
    if std::thread::current().name() == Some("live-pool") || LIVE_POOL_BUSY.load(Ordering::SeqCst) {
        return;
    }
    let taken = LIVE_POOL_THREAD
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .take();
    let Some((sender, handle)) = taken else {
        return;
    };
    drop(sender);
    handle.join().expect("the live-pool thread leaves cleanly");
    trim_retained_heap();
}

#[cfg(test)]
pub(crate) fn on_live_pool_thread<T: Send + 'static>(
    body: impl FnOnce() -> T + Send + 'static,
) -> T {
    let (done_tx, done_rx) = std::sync::mpsc::channel();
    let job: LivePoolJob = Box::new(move || {
        // Freed-but-retained heap from the tests that ran on their own threads before this claim
        // is returned first: those threads' glibc arenas are not the one this long-lived thread
        // allocates from, so without the trim the pool is built ON TOP of their residue (measured
        // under the hosted runner's 12 GiB `memory.max`: 7.6 GiB retained before the first claim,
        // OOM-killed at the bound as the pool was built; 1.4 GiB with the trim).
        trim_retained_heap();
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
        trim_retained_heap();
        let _ = done_tx.send(outcome);
    });
    {
        let mut slot = LIVE_POOL_THREAD
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        slot.get_or_insert_with(spawn_live_pool_thread)
            .0
            .send(job)
            .expect("the live-pool thread accepts work");
    }
    match done_rx.recv().expect("the live-pool thread answers") {
        Ok(value) => value,
        Err(payload) => std::panic::resume_unwind(payload),
    }
}

#[cfg(test)]
/// AT MOST ONE RESIDENT POOL PER SLOT, the positive control of the build-site refusal in
/// `try_process_shared_index_for_pool`. That refusal makes a second pool unbuildable through the
/// memo; this reads the memo back at the end of the floor and of a regen round, so a route that
/// ever installed one another way would still refuse rather than print.
pub(crate) fn shared_index_residency_control() -> Result<usize, String> {
    PROCESS_RESOLVE_INDEX.with(|s| {
        let slots = s.borrow();
        for (slot, pools) in slots.iter().enumerate() {
            if pools.len() > 1 {
                let roots: Vec<Vec<&str>> =
                    pools.keys().map(|k| k.split('\u{1f}').collect()).collect();
                return Err(format!(
                    "SharedIndexMoreThanOneResidentPool: slot {slot} holds {} pools {roots:?} -- \
                     a one-shot reader of another pool must own its index, not leave it in the \
                     shared memo",
                    pools.len()
                ));
            }
        }
        Ok(slots.iter().map(|pools| pools.len()).sum())
    })
}

/// The strict-pool shared index for `source_roots` IF this thread already built it; never builds
/// one. For readers that report on a resolve after the fact (`pre_entry_phase`), where building
/// would repeat the discovery a refused resolve just failed.
pub(crate) fn memoized_process_shared_index(
    source_roots: &[String],
) -> Option<Rc<MultiEntryIndex>> {
    let roots_key = canonical_shared_index_roots(source_roots).join("\u{1f}");
    PROCESS_RESOLVE_INDEX.with(|s| s.borrow()[0].get(&roots_key).cloned())
}

/// Fallible twin of `process_shared_index`. The MEMO IS ONLY WRITTEN ON SUCCESS -- a failed
/// discovery must not install a partial index that every later caller in the process would
/// then read as complete.
#[track_caller]
pub fn try_process_shared_index(source_roots: &[String]) -> Result<Rc<MultiEntryIndex>, String> {
    try_process_shared_index_for_pool(source_roots, false)
}

#[track_caller]
pub fn try_process_shared_index_for_pool(
    source_roots: &[String],
    primary_precedence: bool,
) -> Result<Rc<MultiEntryIndex>, String> {
    let slot = usize::from(primary_precedence);
    let roots = canonical_shared_index_roots(source_roots);
    let roots_key = roots.join("\u{1f}");
    let existing = PROCESS_RESOLVE_INDEX.with(|s| s.borrow()[slot].get(&roots_key).cloned());
    if let Some(idx) = existing {
        return Ok(idx);
    }
    // A SECOND POOL IS REFUSED WHERE IT WOULD BE BUILT, before it is walked, parsed and held
    // beside the first. Every production caller passes the run's own roots or owns a private
    // index for a pool nothing else reads (the audit that retired
    // `gunbc.rung_drop.shared_index_residency_asserted_after_the_run`), so a different key here
    // is a new demand for a second resident pool: carry it to its own index
    // (`build_multi_entry_index`), never into the shared memo.
    let resident = PROCESS_RESOLVE_INDEX.with(|s| s.borrow()[slot].keys().next().cloned());
    if let Some(resident) = resident {
        let site = std::panic::Location::caller();
        return Err(format!(
            "SharedIndexSecondResidentPool: slot {slot} already holds roots {:?}; roots {roots:?} \
             demanded at {}:{} would be a second resident pool on this thread -- a reader of \
             another pool owns its index (build_multi_entry_index), not a slot in the shared memo",
            resident.split('\u{1f}').collect::<Vec<_>>(),
            site.file(),
            site.line()
        ));
    }
    #[cfg(test)]
    yield_live_pool_before_building_another();
    let walk_started = std::time::Instant::now();
    let module_index = if primary_precedence {
        try_build_module_index_primary_precedence(&roots)?
    } else {
        try_build_module_index(&roots)?
    };
    super::pre_entry_phase::record(
        "source_root_walk_and_read",
        super::pre_entry_phase::index_scale(),
        walk_started.elapsed(),
    );
    let idx = Rc::new(new_multi_entry_index_shell(module_index, &roots));
    PROCESS_RESOLVE_INDEX.with(|s| {
        s.borrow_mut()[slot].insert(roots_key, idx.clone());
    });
    Ok(idx)
}

pub(crate) fn new_multi_entry_index_shell(
    source_files: ModuleSourceIndex,
    source_roots: &[String],
) -> MultiEntryIndex {
    new_multi_entry_index_acquired(
        source_files,
        build_module_graph_facts_live(source_roots),
        Default::default(),
    )
}

pub(super) fn new_multi_entry_index_acquired(
    source_files: ModuleSourceIndex,
    module_graph_facts: ModuleGraphFactsLive,
    acquired_syntax: super::provider_acquire::ParsedSources,
) -> MultiEntryIndex {
    MultiEntryIndex {
        generation: next_index_generation(),
        source_files,
        module_graph_facts,
        both_closure_edges: RefCell::new(None),
        #[cfg(test)]
        import_expansions: std::cell::Cell::new(0),
        pool_module_names: std::cell::OnceCell::new(),
        pool_path_lookup: std::cell::OnceCell::new(),
        acquired_syntax,
        reference_reading_parses: std::cell::Cell::new(0),
        parsed_references: RefCell::new(HashMap::new()),
    }
}

pub fn resolve_entry_with_index(
    index: &MultiEntryIndex,
    entry_file: &str,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    resolve_entry_with_index_typed(index, entry_file)
        .map_err(|refusal| refusal.message().to_owned())
}

/// Why an entry did not resolve, split by what the refusal says about the claim.
///
/// A missing entry file or route means the claim's subject was never reached: no observation.
/// A diagnostic inside the entry's closure (a name or type error) is a defect of the corpus the
/// claim stands on: a finding, because nothing compensates a failure at the compiler floor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryResolveRefusal {
    EntryMissing {
        message: String,
    },
    ClosureDiagnostics {
        message: String,
    },
    /// The resolve did not run to a verdict on the corpus (a host budget that cannot be read, an
    /// assembly attribution refusal, an unreadable source): no observation, not a finding.
    ResolveInfrastructure {
        message: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ResolveFailure {
    Diagnostics(String),
    Infrastructure(String),
}

impl From<String> for ResolveFailure {
    fn from(message: String) -> Self {
        Self::Infrastructure(message)
    }
}

impl ResolveFailure {
    pub(crate) fn into_message(self) -> String {
        match self {
            Self::Diagnostics(m) | Self::Infrastructure(m) => m,
        }
    }
}

impl EntryResolveRefusal {
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::EntryMissing { .. } => "EntryMissing",
            Self::ClosureDiagnostics { .. } => "ClosureDiagnostics",
            Self::ResolveInfrastructure { .. } => "ResolveInfrastructure",
        }
    }

    pub fn message(&self) -> &str {
        match self {
            Self::EntryMissing { message }
            | Self::ClosureDiagnostics { message }
            | Self::ResolveInfrastructure { message } => message,
        }
    }
}

/// `resolve_entry_with_index` with the refusal's cause kept typed. The entry's own source is
/// asked for first (`entry_source_from_index_or_disk` fails only when the entry is absent or
/// unreadable); after that the resolver's own `ResolveFailure` decides finding versus no observation.
pub fn resolve_entry_with_index_typed(
    index: &MultiEntryIndex,
    entry_file: &str,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    EntryResolveRefusal,
> {
    let sources = load_sources_for_entry_with_pool(index, entry_file)?;
    let mut options = v1_compiler_compile::run_settle_compile_options(Rc::new(
        crate::v1_compiler_infer::DeclarationScope::EveryDeclaration,
    ));
    Rc::make_mut(&mut options).analyze_equality_key_census = true;
    let (sources, resolved) = super::provider_acquire::compile_in_closed_pool(
        sources,
        options,
        &|module| {
            if index.source_files.contains_key(module) {
                super::provider_acquire::PoolAnswer::Holds
            } else {
                super::provider_acquire::PoolAnswer::Lacks
            }
        },
        &|module| provider_closure_of(index, module),
    )?;
    let entry = super::demand_acquire::resolved_entry(sources, resolved)?;
    Ok((entry.graph, entry.source_indices))
}

impl From<ResolveFailure> for EntryResolveRefusal {
    fn from(failure: ResolveFailure) -> Self {
        match failure {
            ResolveFailure::Diagnostics(message) => Self::ClosureDiagnostics { message },
            ResolveFailure::Infrastructure(message) => Self::ResolveInfrastructure { message },
        }
    }
}

#[cfg(test)]
pub(crate) fn resolved_graph_from_sources(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    strict_graph_from_resolved_sources(&v1_compiler_compile::compile_to_resolved(Rc::new(
        sources.into(),
    )))
}

/// Apply the strict diagnostic gate.
pub(super) fn strict_graph_from_resolved_sources(
    result: &v1_compiler_compile::ResolvedPipelineResult,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    let messages: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
        .map(|d| {
            let span = diagnostic_to_span(d.diagnostic.clone());
            let loc = crate::v1_std_core::render_span_location(span, result.source_indices.clone());
            format!(
                "{loc}: error: [module {}] {}",
                d.module_name,
                diagnostic_to_message(d.diagnostic.clone())
            )
        })
        .collect();
    if !messages.is_empty() {
        return Err(format!(
            "blocking_diagnostics={}\n{}",
            messages.len(),
            messages.join("\n")
        ));
    }

    let graph = result
        .graph
        .clone()
        .ok_or_else(|| "compilation produced no graph".to_string())?;
    Ok((graph, result.source_indices.clone()))
}

pub fn whole_tree_strict_sources(
    source_roots: &[String],
    exclude_substrings: &[String],
) -> Result<WholeTreeStrictSources, String> {
    let index = try_build_module_index(source_roots)?;
    let total = index.len();
    let all_sources: Vec<Rc<v1_compiler_compile::SourceFile>> = index
        .iter()
        .filter(|(module_path, sf)| {
            crate::cli_run::prepared_subject_exclusion_row_for(
                &sf.path,
                module_path,
                exclude_substrings,
            )
            .is_none()
        })
        .map(|(_, sf)| sf.clone())
        .collect();
    if all_sources.is_empty() {
        return Err("whole-tree corpus is empty (no .dag modules under source roots)".to_string());
    }
    let modules_excluded = total - all_sources.len();
    Ok(WholeTreeStrictSources {
        sources: all_sources,
        modules_resolved: total - modules_excluded,
        modules_excluded,
    })
}

pub(crate) fn resolve_entry_file_under_roots(
    source_roots: &[String],
    entry: &str,
) -> Result<String, String> {
    let path = Path::new(entry);
    if path.is_file() {
        return Ok(path.to_string_lossy().into_owned());
    }
    for root in source_roots {
        let root_path = Path::new(root);
        let root_name = root_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if !root_name.is_empty() {
            let prefix = format!("{root_name}/");
            if let Some(suffix) = entry.strip_prefix(&prefix) {
                let candidate = root_path.join(suffix);
                if candidate.is_file() {
                    return Ok(candidate.to_string_lossy().into_owned());
                }
            }
        }
        let candidate = root_path.join(entry);
        if candidate.is_file() {
            return Ok(candidate.to_string_lossy().into_owned());
        }
    }
    Err(format!(
        "entry file does not exist or is not a file: {}",
        entry
    ))
}

#[cfg(test)]
pub(crate) fn import_closure_repo_paths_for_entry(
    entry_path: &str,
    facts: &ModuleGraphFactsLive,
) -> HashSet<String> {
    import_closure_live_paths_with_facts(entry_path, facts)
        .into_iter()
        .map(|p| workspace_relative_repo_path(&p))
        .collect()
}

pub(crate) fn pool_roots_abs(pool_roots: &[String]) -> Vec<String> {
    pool_roots.iter().map(|r| anchor_source_root(r)).collect()
}

pub(crate) fn import_resolution_facts_with_observation(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> ImportResolutionObservation {
    let declared: HashSet<String> = build_module_path_index(&pool_roots_abs(pool_roots))
        .into_iter()
        .map(|(k, _)| k)
        .collect();
    import_resolution_facts_walk(&declared, importer_roots, exclude_substrings)
}

/// THE ONE IMPORTER WALK, over a declared-module set the caller already established. The fatal
/// wrapper above builds that set through the cached index; the accounted acquisition builds it
/// through `try_build_module_path_index` and refuses before this walk would even start, so a
/// refusal never reaches `refuse_module_index`. Both routes walk the same files, in the same
/// order, with the same refusal accounting -- one authority, two outcomes.
pub(crate) fn import_resolution_facts_walk(
    declared: &HashSet<String>,
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> ImportResolutionObservation {
    let abs_importer_roots = pool_roots_abs(importer_roots);
    let mut out = Vec::new();
    let mut observed_paths: HashSet<String> = HashSet::new();
    let mut read_refusals: Vec<(String, String)> = Vec::new();
    for root in &abs_importer_roots {
        let root_path = Path::new(root);
        if !root_path.is_dir() {
            continue;
        }
        let mut dag_files = Vec::new();
        if let Err(cause) = collect_dag_files_tolerant(root_path, &mut dag_files) {
            read_refusals.push((workspace_relative_entry_path(root), cause));
            continue;
        }
        dag_files.sort();
        for file in dag_files {
            let rel = rel_path_for_layer_import(file.path());
            if is_excluded_import_path(&rel, exclude_substrings) {
                continue;
            }
            observed_paths.insert(workspace_relative_entry_path(&rel));
            let content = match file.read() {
                Ok(c) => c,
                Err(e) => {
                    read_refusals.push((workspace_relative_entry_path(&rel), e.to_string()));
                    continue;
                }
            };
            out.extend(import_facts_for_file(&rel, &content, |m| {
                declared.contains(m)
            }));
        }
    }
    ImportResolutionObservation {
        facts: out,
        observed_paths,
        read_refusals,
    }
}

/// THE PER-FILE HALF of `import_resolution_facts`: one importer's `import` lines, each marked
/// declared or not against the pool's module index. One authority for both demands on it -- the
/// population walk above maps it over every importer file, and
/// `cli_run` `dependency_resolution_facts_at` asks it for one.
pub(crate) fn import_facts_for_file(
    rel: &str,
    content: &str,
    is_declared: impl Fn(&str) -> bool,
) -> Vec<ImportResolutionFactRaw> {
    extract_import_paths(content)
        .into_iter()
        .map(|import_module| ImportResolutionFactRaw {
            path: rel.to_string(),
            target_declared: is_declared(&import_module),
            import_module,
        })
        .collect()
}

#[cfg(test)]
pub fn import_resolution_facts(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> Vec<ImportResolutionFactRaw> {
    import_resolution_facts_with_observation(pool_roots, importer_roots, exclude_substrings).facts
}

pub fn module_declaration_facts(pool_roots: &[String]) -> Vec<ModuleDeclarationFactRaw> {
    let abs_pool_roots = pool_roots_abs(pool_roots);
    let mut out: Vec<ModuleDeclarationFactRaw> = build_module_path_index(&abs_pool_roots)
        .into_iter()
        .map(|(module, path)| ModuleDeclarationFactRaw { module, path })
        .collect();
    out.sort_by(|a, b| a.module.cmp(&b.module));
    out
}

/// Project reference edges into the `ImportResolutionFactRaw` channel the module-graph adjacency and
/// closure consumers already read (the `module_graph.dag` single-swap-point contract — downstream is
/// edge-source-agnostic). `strict` drops `AmbiguousBare` edges.
///
/// The tier is per-CONSUMER and the two are not interchangeable:
///   - `false` (keep AmbiguousBare) for the LOADER — over-connection is harmless there, since a
///     superset only compiles extra modules.
///   - `true` for SELECTION — over-connection is not a safety problem
///     here, it is what destroys the answer. Measured: at `false` an entry's median closure is
///     1136 of 2240 modules (homonyms fan every referrer across the pool); at `true` it is 96,
///     the same order as the import-only baseline's 54.
/// Grouping these two under one tier is what made the 2026-07-14 selection repoint look
/// impossible — see `build_module_graph_facts_live_uncached`.
pub fn reference_edges_as_import_facts(
    edges: &[ReferenceEdgeRaw],
    strict: bool,
) -> Vec<ImportResolutionFactRaw> {
    edges
        .iter()
        .filter(|e| !strict || e.resolution != RefEdgeResolution::AmbiguousBare)
        .map(|e| ImportResolutionFactRaw {
            path: e.path.clone(),
            import_module: e.target_module.clone(),
            target_declared: true,
        })
        .collect()
}

/// Preserve the parser's file, line and column through closure-load diagnostics.
pub(crate) fn parse_module_node_located(
    rel: &str,
    content: &str,
) -> Result<(Rc<Node>, Rc<NewlineIndex>), String> {
    let (artifact, lines) = super::pool_acquire::artifact_for(rel, content);
    let indices = Rc::new(im::hashmap! {rel.to_owned() => lines.clone()});
    let result = v1_compiler_parse::parse(v1_compiler_tokenize::module_tokens(artifact), indices);
    let tree = located_module(&result, &lines)?;
    Ok((tree, lines))
}

pub(super) fn located_module(
    result: &crate::v1_compiler_parse::ParseResult,
    lines: &Rc<NewlineIndex>,
) -> Result<Rc<crate::v1_std_core::Node>, String> {
    let rel = &lines.file;
    if let Some(error) = &result.error {
        let span = crate::v1_std_core::diagnostic_to_span(error.diagnostic.clone());
        let message = crate::v1_std_core::diagnostic_to_message(error.diagnostic.clone());
        let source_indices = Rc::new(im::hashmap! {rel.clone() => lines.clone()});
        return Err(format!(
            "parse-failed at {}: {message}",
            crate::v1_std_core::render_span_location(span.clone(), source_indices.clone())
        ));
    }
    result
        .module
        .clone()
        .ok_or_else(|| format!("parse-failed at {rel}: parser produced no module and no error"))
}

/// THE POOL-WIDE HALF OF THE REFERENCE-EDGE PRODUCER: which pool module declares each exported
/// name, and the set of declared module names. It is the only input to a file's reference edges
/// that is a fact about the whole pool, and it is a fact about declaration HEADS, so it is read
/// with the heads reading of the grammar (`v1.compiler.parse.parse_heads_with_table`) -- the same
/// reading `module_path_index::parse_module_binding` and the pool census already take, over the
/// same shared token acquisition (`pool_acquire`). Bodies are not built here: a body's
/// grammaticality is owned by the required parse sweep and by the front end of whatever closure
/// is compiled, so building every pool body to read its declaration names was work no consumer of
/// this half demanded (gunbc.design_argument::demand_before_materialization, and the precedent stated at `parse_module_binding`).
///
/// What that narrows, stated exactly: a pool file whose heads parse but whose BODY does not now
/// contributes its declared names, where the full reading skipped it. Such a file refuses at the
/// required parse sweep and in any closure that compiles it.
pub(crate) struct ReferencePoolNames {
    pub(crate) decl_index: HashMap<String, BTreeSet<String>>,
    pub(crate) module_names: HashSet<String>,
}

thread_local! {
    static REFERENCE_POOL_NAMES_CACHE: RefCell<HashMap<String, Rc<ReferencePoolNames>>> =
        RefCell::new(HashMap::new());
}

impl ReferencePoolNames {
    /// THE ONE NAME DERIVATION, over declaration heads in pool-precedence order: a module name
    /// already claimed does not re-contribute (first-root-wins, as `build_module_path_index`).
    /// Both acquisitions below feed it, so the index is one function of the heads reading and not
    /// two walks that agree by care.
    fn from_heads_modules<'a>(
        modules: impl IntoIterator<Item = (String, &'a Rc<crate::v1_std_core::Node>)>,
    ) -> Self {
        let mut decl_index: HashMap<String, BTreeSet<String>> = HashMap::new();
        let mut module_names: HashSet<String> = HashSet::new();
        for (module_name, tree) in modules {
            if !module_names.insert(module_name.clone()) {
                continue;
            }
            for name in collect_module_decl_names(tree) {
                decl_index
                    .entry(name)
                    .or_default()
                    .insert(module_name.clone());
            }
        }
        ReferencePoolNames {
            decl_index,
            module_names,
        }
    }
}

/// The name index for a consumer that holds no resolve index (the whole-pool selection tier's
/// affected-set demand): its own heads walk over the roots, into the same derivation.
///
/// A ledger row directory whose roster cannot be derived is not a tolerable read miss: a short
/// pool-name set would silently drop the roster module's names. This wrapper keeps that refusal
/// fatal for its legacy consumers, while the accounted variant below hands the SAME located
/// refusal to callers — the review census — that must contain it as an outcome, not die at it.
pub(crate) fn reference_pool_names(pool_roots: &[String]) -> Rc<ReferencePoolNames> {
    reference_pool_names_accounted(pool_roots).unwrap_or_else(|cause| panic!("{cause}"))
}

/// The same walk, with the roster-derivation refusal carried as a value: `Err(cause)` names the
/// located failure (`acquire_dir_files`' own words — the path, the reserved identity, the fix).
/// An accountable consumer turns that into its own typed refusal; nothing here shortens the
/// pool silently, and nothing here exits the process.
pub(crate) fn reference_pool_names_accounted(
    pool_roots: &[String],
) -> Result<Rc<ReferencePoolNames>, String> {
    let abs_pool_roots = pool_roots_abs(pool_roots);
    let key = abs_pool_roots.join("\u{1e}");
    if let Some(hit) = REFERENCE_POOL_NAMES_CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return Ok(hit);
    }
    // A PROCESS-WIDE POOL FILL. The heads index is built once per pool per process and then
    // served to every consumer. Unrecorded, it was billed as the own CPU of whichever claim
    // first reached an import-less file.
    let started = std::time::Instant::now();
    let mut heads: Vec<(String, Rc<crate::v1_std_core::Node>)> = Vec::new();
    for root in &abs_pool_roots {
        let root_path = Path::new(root);
        if !root_path.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        collect_dag_files_tolerant(root_path, &mut files)?;
        files.sort();
        for file in files {
            let rel = rel_path_for_layer_import(file.path());
            let Ok(content) = file.read() else {
                continue;
            };
            let Some(module_name) = extract_module_path(&content) else {
                continue;
            };
            let Some(tree) = parse_module_heads_tolerant(&rel, &content) else {
                continue;
            };
            heads.push((module_name, tree));
        }
    }
    let names = Rc::new(ReferencePoolNames::from_heads_modules(
        heads.iter().map(|(m, t)| (m.clone(), t)),
    ));
    super::pre_entry_phase::record(
        "reference_pool_names_heads",
        super::pre_entry_phase::index_scale(),
        started.elapsed(),
    );
    REFERENCE_POOL_NAMES_CACHE.with(|c| c.borrow_mut().insert(key, names.clone()));
    Ok(names)
}

/// The heads reading of one pool file, `None` on a heads-grammar refusal. It is the pooled
/// file-local reading (`pool_acquire::heads_reading_for`): the same parse over the same tokens,
/// newline index and empty intern table this function used to run itself, so it is served rather
/// than parsed again -- and, since a heads-only lex is no longer pinned, rather than re-lexed.
fn parse_module_heads_tolerant(rel: &str, content: &str) -> Option<Rc<crate::v1_std_core::Node>> {
    let reading = super::pool_acquire::heads_reading_for(rel, content);
    if reading.error.is_some() {
        return None;
    }
    reading.module.clone()
}

/// One file's answer from the reference-edge producer.
pub(crate) enum FileReferenceEdges {
    /// The file's reference edges, every tier (`reference_edges_as_import_facts` filters).
    Edges(Vec<ReferenceEdgeRaw>),
    /// An import-less file the producer could not answer for, with the located cause.
    Unaccounted(String),
}

pub(crate) struct ParsedFileReferences {
    pub(crate) bare: std::collections::HashSet<String>,
    pub(crate) chains: Vec<Vec<String>>,
    pub(crate) positions: super::BarePositions,
    /// Type names at the AUTHORED type positions of the raw parse, which `collect_node_refs`
    /// does not read because it was written for the prepared tree: there a parameter's type is
    /// its `type_annotation`, while the parser puts it in the parameter's children and puts a
    /// return or field type in `inferred: Resolved`. Kept apart from `bare` so the reference-edge
    /// producer's population is unchanged by this reader.
    pub(crate) authored_types: std::collections::HashSet<String>,
    /// A cast needs the declaration carrying its representation at run time.
    /// A primitive return annotation alone makes no such read.
    pub(crate) cast_targets: BTreeSet<String>,
    /// The module paths the file's `import` lines name, as the parser read them.
    pub(crate) imports: Vec<String>,
    pub(crate) module_declared: BTreeSet<String>,
    pub(crate) declared_keys: Vec<Rc<crate::v1_compiler_infer::RealizationEdge>>,
    /// The full paths a runtime key row this module declares lists,
    /// split into segments: dependency edges no expression in the file spells.
    pub(crate) declared_key_chains: Vec<Vec<String>>,
}

#[test]
fn raw_type_positions_reach_their_own_providers() {
    let body = r#"module client
fn tag(s: String) -> String { s as cast.home.Tag as String }
type Dispatch { invoke: fn(String) -> callback.home.Result }
service client.Reader {
  operation Read {
    requires authority.home.Network
    input { name: String }
    output { success: Bool from "exit_success" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit nonzero => String "failed" }
  }
}
"#;
    let names = HashSet::from([
        "cast.home".to_owned(),
        "callback.home".to_owned(),
        "authority.home".to_owned(),
    ]);
    let refs = parsed_file_references("client.dag", body, "client", &names).unwrap();
    for key in [
        "cast.home.Tag",
        "callback.home.Result",
        "authority.home.Network",
    ] {
        assert!(
            refs.authored_types.contains(key),
            "missing {key} in {:?}",
            refs.authored_types
        );
    }
}

/// The authored type positions of a RAW parse (see `ParsedFileReferences::authored_types`),
/// over every slot of every node.
fn raw_parse_authored_type_names(
    node: &Rc<crate::v1_std_core::Node>,
    out: &mut std::collections::HashSet<String>,
    casts: &mut BTreeSet<String>,
) {
    if matches!(&*node.expr_data, crate::v1_std_core::ExprData::ExprCast) {
        for ty in node.children.iter().skip(1) {
            casts.insert(ty.name.clone());
            raw_type_names(ty, out);
        }
    }
    if node.name == "requires"
        && matches!(&*node.expr_data, crate::v1_std_core::ExprData::NoExprData)
    {
        for ty in node.children.iter() {
            raw_type_names(ty, out);
        }
    }
    if let Some(ty) = raw_declared_type(node) {
        raw_type_names(&ty, out);
    }
    if let Some(ty) = &node.type_annotation {
        raw_type_names(ty, out);
    }
    // A `uses` binding (`uses net: std.resources.Network`) carries its resource type the way a
    // parameter carries its type: as the binding node's child. Missing it dropped the declaring
    // module from both the module-path closure and the bare gate.
    for binding in node.params.iter().chain(node.uses.iter()) {
        for ty in binding.children.iter() {
            raw_type_names(ty, out);
        }
    }
    let slots = node
        .children
        .iter()
        .chain(node.params.iter())
        .chain(node.properties.iter())
        .chain(node.uses.iter())
        .chain(node.body.iter())
        .chain(node.transport.iter());
    for child in slots {
        raw_parse_authored_type_names(child, out, casts);
    }
}

/// The type the parser recorded as `inferred: Resolved` on a declaration, field or operation.
fn raw_declared_type(node: &Rc<crate::v1_std_core::Node>) -> Option<Rc<crate::v1_std_core::Node>> {
    match node.inferred.as_deref() {
        Some(crate::v1_std_core::InferredNode::Resolved { node: ty }) => Some(ty.clone()),
        _ => None,
    }
}

/// The type names of one raw type node. Only expression-free nodes are types: a parameter's
/// children also carry its default VALUE, which is an expression, not a type. A child carrying its
/// own declared type is a FIELD of a record type (an operation's `output { context: T }`, a
/// variant's payload): its name is a label and only its type is read.
fn raw_type_names(ty: &Rc<crate::v1_std_core::Node>, out: &mut std::collections::HashSet<String>) {
    use crate::v1_std_core::ExprData;
    if !matches!(&*ty.expr_data, ExprData::NoExprData) {
        return;
    }
    if !ty.name.is_empty() {
        out.insert(ty.name.clone());
    }
    for child in ty.children.iter().chain(ty.params.iter()) {
        match raw_declared_type(child) {
            Some(field_type) => raw_type_names(&field_type, out),
            None => raw_type_names(child, out),
        }
    }
    if ty.connective == crate::v1_std_core::Connective::Arrow {
        if let Some(result) = raw_declared_type(ty) {
            raw_type_names(&result, out);
        }
    }
    if let Some(annotation) = &ty.type_annotation {
        raw_type_names(annotation, out);
    }
}

/// The walk behind `ParsedFileReferences`, or the located cause it could not answer. A binder
/// form the collector cannot name, or an occurrence count that does not reconcile, is a refusal
/// rather than a smaller answer: either would publish a binder set that is known incomplete.
pub(crate) fn parsed_file_references(
    rel: &str,
    content: &str,
    self_module: &str,
    module_names: &HashSet<String>,
) -> Result<ParsedFileReferences, String> {
    let (tree, lines) = parse_module_node_located(rel, content)?;
    parsed_file_references_in_tree(
        self_module,
        &mut |name| module_names.contains(name),
        &tree,
        &lines,
    )
}

pub(crate) fn parsed_import_paths(tree: &Rc<crate::v1_std_core::Node>) -> Vec<String> {
    crate::v1_std_core::module_imports(tree.clone())
        .iter()
        .map(|import| import.name.clone())
        .filter(|path| !path.is_empty())
        .collect()
}

pub(super) fn parsed_file_references_in_tree(
    self_module: &str,
    module_exists: &mut dyn FnMut(&str) -> bool,
    tree: &Rc<crate::v1_std_core::Node>,
    lines: &Rc<NewlineIndex>,
) -> Result<ParsedFileReferences, String> {
    let mut bare: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut chains: Vec<Vec<String>> = Vec::new();
    // `collect_node_refs` recovers a lambda parameter's name from its authored span, so the
    // file's newline index rides beside the tree; a missing index would leave those names unbound
    // and let them resolve as references.
    let file_indices = Rc::new(im::hashmap! {lines.file.clone() => lines.clone()});
    let mut classify = ExprVarClassification {
        module_exists,
        module_path_heads: std::collections::HashSet::new(),
        dotted_head_nodes: std::collections::HashSet::new(),
        tally: BTreeMap::new(),
        module: self_module.to_string(),
        occurrences: 0,
        free_reference_edges: 0,
        bound_occurrences_suppressed: 0,
        chain_head_occurrences: 0,
        refusals: Vec::new(),
        bare_positions: Default::default(),
    };
    for item in tree.children.iter() {
        collect_node_refs(item, &mut bare, &mut chains, &file_indices, &mut classify);
    }
    // TWO CAUSES, NOT ONE, because they have different remedies: a binder refusal names a
    // syntax the collector must learn, and a reconciliation miss names an accounting defect in
    // the collector itself (review 55667).
    if !classify.refusals.is_empty() {
        return Err(classify.refusals.join("; "));
    }
    if !classify.reconciles() {
        let detail: Vec<String> = classify
            .tally
            .iter()
            .map(|(cls, count)| format!("{cls:?}={count}"))
            .collect();
        return Err(format!(
            "{self_module}: occurrence-accounting mismatch (collector tally: {})",
            detail.join(", ")
        ));
    }
    let positions = std::mem::take(&mut classify.bare_positions);
    let mut authored_types = std::collections::HashSet::new();
    let mut cast_targets = BTreeSet::new();
    raw_parse_authored_type_names(tree, &mut authored_types, &mut cast_targets);
    let imports = parsed_import_paths(tree);
    let declared_keys = declared_row_keys(tree, self_module);
    let declared_key_chains = declared_keys
        .iter()
        .filter(|edge| crate::v1_compiler_infer::runtime_key_reader_designates((*edge).clone()))
        .map(|edge| edge.name.split('.').map(str::to_string).collect())
        .collect();
    Ok(ParsedFileReferences {
        bare,
        chains,
        positions,
        authored_types,
        cast_targets,
        imports,
        module_declared: super::collect_module_decl_names(tree).into_iter().collect(),
        declared_keys,
        declared_key_chains,
    })
}

/// A RUNTIME KEY ROW IS A REFERENCE SITE. `v1.compiler.infer` `runtime_key_readers` names the rows
/// (`DeclaredKeyRow`) whose string elements a host reads BY NAME at execution -- an ingress entry's
/// `*_served_handlers`, the witness frame's host reads -- and `runtime_key_reader_designates`
/// decides which elements name a foreign module. A key spelled by its full path is a
/// dependency edge exactly like a qualified reference, and nothing else in the file carries it:
/// when an entry's only mention of its handler module is the key, a closure built from references
/// alone omits the module, and the host refuses its own launch (the fabric storage unit after
/// #18431 removed the import that had carried the edge). Both predicates are the realization
/// audit's own, so the module this edge loads is the one that audit then requires to declare the
/// key, and a key whose module no root holds is still refused there, by name.
fn declared_row_keys(
    tree: &Rc<crate::v1_std_core::Node>,
    self_module: &str,
) -> Vec<Rc<crate::v1_compiler_infer::RealizationEdge>> {
    crate::v1_compiler_infer_demand_key::declared_row_keys(
        self_module.to_owned(),
        tree.children.clone(),
    )
    .iter()
    .cloned()
    .collect()
}

pub(crate) fn reference_edges_for_file(
    rel: &str,
    content: Option<&str>,
    names: &ReferencePoolNames,
) -> FileReferenceEdges {
    reference_edges_for_file_on_demand(rel, content, || names)
}

/// The same per-file answer with the pool name index DEMANDED rather than supplied. An unreadable
/// file is decided from its own bytes and never builds the whole-pool heads index. EVERY readable
/// file, import-bearing or not, answers its reference edges: an `import` line declares some of a
/// module's dependencies, not all of them (`v2.std.artifact` imports three modules and reaches
/// `v2.std.refinement` only by qualified reference), so imports never own a file's edge set.
pub(crate) fn reference_edges_for_file_on_demand<
    R: std::ops::Deref<Target = ReferencePoolNames>,
>(
    rel: &str,
    content: Option<&str>,
    names: impl FnOnce() -> R,
) -> FileReferenceEdges {
    let Some(content) = content else {
        return FileReferenceEdges::Unaccounted("unreadable".to_string());
    };
    let names = names();
    let names: &ReferencePoolNames = &names;
    let Some(self_module) = extract_module_path(content) else {
        return FileReferenceEdges::Unaccounted("no-module-line".to_string());
    };
    let refs = match parsed_file_references(rel, content, &self_module, &names.module_names) {
        Ok(refs) => refs,
        Err(cause) => return FileReferenceEdges::Unaccounted(cause),
    };
    let ParsedFileReferences {
        bare,
        chains,
        imports,
        authored_types,
        declared_key_chains,
        ..
    } = refs;
    // TYPE POSITIONS ARE REFERENCES TOO -- ONE RULE PER SPELLING (roadmap node
    // namespace-reference-derived-closure, type-position arm; plan leaf #17993; manager ruling: a
    // DOTTED type path takes the same route as a dotted call chain, a BARE type name the same
    // route as a bare call -- no new tier). `raw_parse_authored_type_names` fills this list with
    // every type the file's syntax declares in signature, field, parameter, annotation, uses and
    // transport positions. The qualified-callable demand (v1 qualified_result_type) already
    // ACQUIRES these owner modules -- the qualified-reference witness records a referrer acquiring
    // std.measure for `std.measure.BitWidth` in a return type -- while this edge loop DROPPED the
    // list, so a full-path type named in a signature recorded no owner and the reference-derived
    // closure could drop a module a program needs. Both loops below are UNCHANGED; each is now
    // fed a second list: dotted type paths join the chain walk, bare type names the bare walk.
    let mut type_chain_paths: Vec<Vec<String>> = Vec::new();
    let mut bare_type_names: Vec<String> = Vec::new();
    for ty in &authored_types {
        if ty.contains('.') {
            type_chain_paths.push(ty.split('.').map(str::to_string).collect());
        } else {
            bare_type_names.push(ty.clone());
        }
    }
    // Resolve to per-file (target_module → strongest confidence).
    let mut file_edges: std::collections::BTreeMap<String, RefEdgeResolution> =
        std::collections::BTreeMap::new();
    let mut upgrade = |m: String, res: RefEdgeResolution| {
        let entry = file_edges.entry(m).or_insert(res);
        if res.rank() > entry.rank() {
            *entry = res;
        }
    };
    for chain in chains
        .iter()
        .chain(type_chain_paths.iter())
        .chain(declared_key_chains.iter())
    {
        if let Some(m) =
            longest_declared_module_prefix(chain, |name| names.module_names.contains(name))
        {
            if m != self_module {
                upgrade(m, RefEdgeResolution::Qualified);
            }
        }
    }
    for name in bare.iter().chain(bare_type_names.iter()) {
        // A kernel or container spelling binds no module (`is_substrate_vocabulary`), so
        // it is never an edge: `String` in `std.primitives` once resolved UniqueBare to
        // std.string_type, a module the resolver never loads for that spelling.
        if super::is_substrate_vocabulary(name) {
            continue;
        }
        // LEXICAL BINDING, NOT PROXIMITY, IN A FILE THAT IMPORTS: a bare name there is a local
        // declaration or a name the file imports (the import edge already carries that), so
        // guessing a pool declarer for it is a heuristic the closed substrate never needs. It
        // manufactured a phantom edge from `std.optional { Present }` importers to a fixture that
        // merely declares the same spelling. Import-less files use the same on-chain UniqueBare
        // rule below — not a leftover proximity rank.
        if !imports.is_empty() {
            continue;
        }
        if let Some(mods) = names.decl_index.get(name) {
            // Same-module declaration wins by lexical scope (namespace-only): a bare name the
            // referencing file itself declares resolves LOCALLY — no cross-module edge. This
            // is what keeps a ubiquitous fixture `data` (e.g. `live_tree_disposition`,
            // declared top-level in ~670 test files) from fanning every referrer out to every
            // declarer.
            if mods.contains(&self_module) {
                continue;
            }
            use crate::v1_compiler_infer_occurrence_binding::ModulePathBindingProjection::*;
            match pick_importless_bare(&self_module, mods.iter().map(String::as_str)).as_ref() {
                ModulePathBindingMiss => {}
                ModulePathBindingHit { owner } => {
                    upgrade(owner.clone(), RefEdgeResolution::UniqueBare)
                }
                ModulePathBindingAmbiguous { owners } => {
                    if std::env::var("REFAMBIG_DUMP").is_ok() {
                        let is_witness = rel.contains("/test/");
                        let cands: Vec<&str> = owners.iter().map(String::as_str).collect();
                        eprintln!(
                            "REFAMBIG\t{}\t{}\t{}\t{}",
                            if is_witness { "witness" } else { "compile" },
                            rel,
                            name,
                            cands.join(",")
                        );
                    }
                    for t in owners.iter() {
                        upgrade(t.clone(), RefEdgeResolution::AmbiguousBare);
                    }
                }
            }
        }
    }
    FileReferenceEdges::Edges(
        file_edges
            .into_iter()
            .map(|(m, res)| ReferenceEdgeRaw {
                path: rel.to_string(),
                target_module: m,
                resolution: res,
            })
            .collect(),
    )
}

/// Reference-derived analogue of `import_resolution_facts`: emit one edge per (file, referenced
/// module). Same row shape channel as import facts, plus a `resolution` confidence tag. Cached by
/// (pool_roots, importer_roots, excludes). The whole-pool map of `reference_edges_for_file`; its
/// demand is the affected-set consumers', which ask about every file.
pub fn reference_resolution_facts(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> Vec<ReferenceEdgeRaw> {
    let abs_pool_roots = pool_roots_abs(pool_roots);
    let abs_importer_roots = pool_roots_abs(importer_roots);
    let cache_key = format!(
        "{}\u{1f}{}\u{1f}{}",
        abs_pool_roots.join("\u{1e}"),
        abs_importer_roots.join("\u{1e}"),
        exclude_substrings.join("\u{1e}")
    );
    if let Some(cached) = REFERENCE_EDGE_CACHE.with(|c| c.borrow().get(&cache_key).cloned()) {
        return cached;
    }
    // THE POOL'S OWN NAME INDEX IS ACCOUNTED TOO. A ledger row directory whose roster cannot be
    // derived (a physical roster.dag, an unreadable sibling) refuses HERE, in the same ledger as
    // every other accounting refusal, so the review census — the consumer that must contain
    // refusals as values — sees a located outcome instead of a process death. Before this, this
    // one walk panicked on the very failure every other walk in this function reports.
    let names = match reference_pool_names_accounted(pool_roots) {
        Ok(names) => names,
        Err(cause) => {
            let unaccounted = vec![ReferenceAccountingRefusal {
                path: abs_pool_roots.join("\u{1e}"),
                cause: format!("the pool's name index could not be derived: {cause}"),
            }];
            REFERENCE_UNACCOUNTED_CACHE
                .with(|c| c.borrow_mut().insert(cache_key.clone(), unaccounted));
            REFERENCE_EDGE_CACHE.with(|c| c.borrow_mut().insert(cache_key, Vec::new()));
            return Vec::new();
        }
    };
    let mut unaccounted: Vec<ReferenceAccountingRefusal> = Vec::new();
    let mut edges: Vec<ReferenceEdgeRaw> = Vec::new();
    for root in &abs_importer_roots {
        let root_path = Path::new(root);
        if !root_path.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        if let Err(cause) = collect_dag_files_tolerant(root_path, &mut files) {
            unaccounted.push(ReferenceAccountingRefusal {
                path: cause,
                cause: "the pool root's ledger roster could not be derived".to_string(),
            });
            continue;
        }
        files.sort();
        for file in files {
            let rel = rel_path_for_layer_import(file.path());
            if is_excluded_import_path(&rel, exclude_substrings) {
                continue;
            }
            let content = file.read().ok();
            match reference_edges_for_file(&rel, content.as_deref(), &names) {
                FileReferenceEdges::Edges(file_edges) => edges.extend(file_edges),
                FileReferenceEdges::Unaccounted(cause) => {
                    unaccounted.push(ReferenceAccountingRefusal {
                        path: rel.clone(),
                        cause,
                    })
                }
            }
        }
    }

    unaccounted.sort_by(|a, b| a.path.cmp(&b.path));
    REFERENCE_UNACCOUNTED_CACHE.with(|c| c.borrow_mut().insert(cache_key.clone(), unaccounted));
    REFERENCE_EDGE_CACHE.with(|c| c.borrow_mut().insert(cache_key, edges.clone()));
    edges
}

#[cfg(test)]
mod live_pool_thread_tests {
    use super::*;

    fn one_module_pool(tag: &str) -> (PathBuf, Vec<String>) {
        // Under the workspace `target/` (gitignored): the module-graph facts normalize every pool
        // path repo-relative and refuse one outside the workspace.
        let root = process_workspace_root().join("target").join(format!(
            "gunbc-live-pool-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock after epoch")
                .as_nanos()
        ));
        std::fs::create_dir_all(root.join("fx")).unwrap();
        std::fs::write(
            root.join("fx/one.dag"),
            "module fx.one\nfn one() -> Int { 1 }\n",
        )
        .unwrap();
        let roots = vec![root.to_string_lossy().into_owned()];
        (root, roots)
    }

    /// THE ROUTE, not only the answer: two separate claims reach ONE index. The discriminating red
    /// is the per-test-thread shape this replaces -- the second call below, run on a fresh thread,
    /// builds a new index with a new generation.
    #[test]
    fn two_claims_on_the_live_pool_thread_share_one_index() {
        // Start from no live pool: an earlier test may have left the live-pool thread holding
        // ITS fixture pool, and a second pool on that thread is refused at the build site
        // (SharedIndexSecondResidentPool, #12831).
        yield_live_pool_before_building_another();
        let (root, roots) = one_module_pool("route");
        let first = {
            let roots = roots.clone();
            on_live_pool_thread(move || process_shared_index_or_refuse(&roots).generation)
        };
        let second = {
            let roots = roots.clone();
            on_live_pool_thread(move || process_shared_index_or_refuse(&roots).generation)
        };
        let elsewhere =
            std::thread::spawn(move || process_shared_index_or_refuse(&roots).generation)
                .join()
                .unwrap();
        let _ = std::fs::remove_dir_all(root);
        assert_eq!(first, second, "the live-pool thread kept its index");
        assert_ne!(first, elsewhere, "a fresh thread builds its own");
    }

    /// THE POOL DOES NOT OUTLIVE ITS BLOCK. When another thread builds a pool of its own, the
    /// live-pool thread's pool is released first, so the next claim meets a rebuilt index. The red
    /// this discriminates is a thread that holds its pool under every later test's own pool.
    #[test]
    fn another_threads_pool_build_releases_the_live_pool() {
        // Start from no live pool: an earlier test may have left the live-pool thread holding
        // ITS fixture pool, and a second pool on that thread is refused at the build site
        // (SharedIndexSecondResidentPool, #12831).
        yield_live_pool_before_building_another();
        let (root, roots) = one_module_pool("release");
        let (other_root, other_roots) = one_module_pool("release-other");
        let generation = |roots: Vec<String>| {
            on_live_pool_thread(move || process_shared_index_or_refuse(&roots).generation)
        };
        let first = generation(roots.clone());
        let held = generation(roots.clone());
        std::thread::spawn(move || {
            process_shared_index_or_refuse(&other_roots);
        })
        .join()
        .unwrap();
        let after_release = generation(roots);
        let _ = std::fs::remove_dir_all(root);
        let _ = std::fs::remove_dir_all(other_root);
        assert_eq!(first, held, "back-to-back claims share the pool");
        assert_ne!(
            first, after_release,
            "the pool outlived another thread's build"
        );
    }

    /// A claim that fails on the live-pool thread reds its own test with its own message, and the
    /// thread survives to serve the next claim.
    #[test]
    fn a_panic_on_the_live_pool_thread_reds_the_caller_and_the_thread_survives() {
        let payload = std::panic::catch_unwind(|| {
            on_live_pool_thread::<()>(|| panic!("planted live-pool failure"))
        })
        .expect_err("the planted panic reaches the caller");
        assert_eq!(
            payload.downcast_ref::<&str>().copied(),
            Some("planted live-pool failure")
        );
        assert_eq!(on_live_pool_thread(|| 7), 7);
    }
}

fn floor_heap_in_use() -> Option<u64> {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        // SAFETY: mallinfo2 reads allocator bookkeeping and changes nothing.
        let mi = unsafe { libc::mallinfo2() };
        Some((mi.uordblks + mi.hblkhd) as u64)
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    {
        None
    }
}

/// THE MODULE-LEVEL CLASSES A LEAVE-ONE-OUT READING CAN REMOVE WHOLE. Each is one field of every
/// `TypedModule`, dropped for ALL modules at once, so a structure one module links from another
/// (a TypeEnv parent, an interface import) goes with its class rather than surviving through the
/// link. A field INSIDE one of these (a TypeEnv map) cannot be removed this way: every environment
/// holds its own copy and other environments reach it through their parent links, so its exclusive
/// bytes are not observable by dropping, and its enclosing class's figure is their upper bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypedModuleClass {
    TypeEnv,
    TypeEnvCache,
    FuncEnv,
    Interface,
    ModuleItemRegistry,
    Items,
    ModuleNodes,
    OccurrenceTransport,
}

impl TypedModuleClass {
    pub(crate) const ALL: [TypedModuleClass; 8] = [
        TypedModuleClass::TypeEnv,
        TypedModuleClass::TypeEnvCache,
        TypedModuleClass::FuncEnv,
        TypedModuleClass::Interface,
        TypedModuleClass::ModuleItemRegistry,
        TypedModuleClass::Items,
        TypedModuleClass::ModuleNodes,
        TypedModuleClass::OccurrenceTransport,
    ];

    pub(crate) fn name(self) -> &'static str {
        match self {
            TypedModuleClass::TypeEnv => "type_env",
            TypedModuleClass::TypeEnvCache => "type_env_cache",
            TypedModuleClass::FuncEnv => "func_env",
            TypedModuleClass::Interface => "interface",
            TypedModuleClass::ModuleItemRegistry => "module_item_registry",
            TypedModuleClass::Items => "items",
            TypedModuleClass::ModuleNodes => "module_nodes",
            TypedModuleClass::OccurrenceTransport => "occurrence_transport",
        }
    }
}

/// One leave-one-out drop, as raw readings: the allocator's live bytes with every class held,
/// after dropping ONE class first, and after dropping the rest. What they mean -- the class's
/// exclusive bytes, the graph's total, what the classes share -- is decided by
/// `gunbc.floor.typed_graph_exclusive_bytes` `typed_graph_exclusive_report`; this reader only reads. A
/// graph or module list another owner keeps refuses, because dropping it would free nothing.
pub(crate) struct ExclusiveBytesReading {
    /// How many classes were dropped together: 1 for a single class, more for a joint set.
    pub members: usize,
    pub modules: usize,
    pub in_use_all: u64,
    pub in_use_after_class: u64,
    pub in_use_end: u64,
    pub ancestry_entries: u64,
    pub own_entries: u64,
}

/// Drops every class in `classes` first, together, while every other class is held: one class gives
/// that class's exclusive bytes; a set gives the bytes the set holds JOINTLY -- what removing all of it
/// would save, including nodes its members share with each other and with nothing else.
pub(crate) fn typed_module_class_exclusive_bytes(
    graph: Rc<v1_compiler_compile::ResolvedGraph>,
    classes: &[TypedModuleClass],
) -> Result<ExclusiveBytesReading, String> {
    let graph = Rc::try_unwrap(graph)
        .map_err(|g| format!("the graph has {} other owner(s)", Rc::strong_count(&g) - 1))?;
    let modules = Rc::try_unwrap(graph.modules).map_err(|m| {
        format!(
            "the module list has {} other owner(s)",
            Rc::strong_count(&m) - 1
        )
    })?;
    let module_count = modules.len();
    let ancestry_entries: u64 = modules
        .iter()
        .map(|m| m.type_env.ancestry_str_bindings.len() as u64)
        .sum();
    let own_entries: u64 = modules
        .iter()
        .map(|m| m.type_env.str_bindings.len() as u64)
        .sum();
    let mut owned = Vec::with_capacity(module_count);
    for m in modules {
        owned.push(Rc::try_unwrap(m).map_err(|m| {
            format!(
                "module {} has {} other owner(s)",
                m.type_env.module_path,
                Rc::strong_count(&m) - 1
            )
        })?);
    }
    // Every class of every module is moved into its own column, so the chosen column is the only
    // thing dropped and the rest -- including the graph-level registry and diagnostics -- stays held.
    let mut chosen: Vec<Box<dyn std::any::Any>> = Vec::with_capacity(module_count);
    let mut kept: Vec<Box<dyn std::any::Any>> = Vec::with_capacity(module_count * 8);
    for m in owned {
        let fields: [(TypedModuleClass, Box<dyn std::any::Any>); 8] = [
            (TypedModuleClass::TypeEnv, Box::new(m.type_env)),
            (TypedModuleClass::TypeEnvCache, Box::new(m.type_env_cache)),
            (TypedModuleClass::FuncEnv, Box::new(m.func_env)),
            (TypedModuleClass::Interface, Box::new(m.interface)),
            (
                TypedModuleClass::ModuleItemRegistry,
                Box::new(m.item_registry),
            ),
            (TypedModuleClass::Items, Box::new(m.items)),
            (TypedModuleClass::ModuleNodes, Box::new(m.module)),
            (
                TypedModuleClass::OccurrenceTransport,
                Box::new(m.occurrence_transport),
            ),
        ];
        for (k, v) in fields {
            if classes.contains(&k) {
                chosen.push(v);
            } else {
                kept.push(v);
            }
        }
    }
    let in_use_all = floor_heap_in_use().ok_or("no allocator reading on this target")?;
    drop(chosen);
    let after = floor_heap_in_use().ok_or("no allocator reading on this target")?;
    drop(kept);
    drop(graph.item_registry);
    drop(graph.diagnostics);
    let end = floor_heap_in_use().ok_or("no allocator reading on this target")?;
    Ok(ExclusiveBytesReading {
        members: classes.len(),
        modules: module_count,
        in_use_all,
        in_use_after_class: after,
        in_use_end: end,
        ancestry_entries,
        own_entries,
    })
}

/// THE STRICT REFUSAL COUNTS ONLY WHAT BLOCKS, AND NAMES THE MODULE. One fixture carries exactly one
/// blocking diagnostic and one advisory (a call through a function value, reported as a lower-bound
/// effect summary with non-error severity). The refusal must head its list with
/// `blocking_diagnostics=1`, print that one line with its module, and leave the advisory out -- and
/// the advisory must really have been raised, or its absence would prove nothing.
#[cfg(test)]
mod strict_refusal_counts_blocking_diagnostics {
    use super::*;

    const FIXTURE: &str = "module refusal_count_fixture\n\
        fn host(agree: fn(Int, Int) -> Bool) -> Bool { agree(1, 2) }\n\
        fn broken(x: NoSuchDeclaredType) -> Int { 1 }\n";

    fn fixture_sources() -> Vec<Rc<v1_compiler_compile::SourceFile>> {
        vec![Rc::new(v1_compiler_compile::SourceFile {
            path: "refusal_count_fixture.dag".to_string(),
            content: FIXTURE.to_string(),
        })]
    }

    #[test]
    fn one_blocker_is_counted_and_named_and_the_advisory_is_not() {
        let result = std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                let raw = v1_compiler_compile::compile_to_resolved(Rc::new(
                    fixture_sources().into(),
                ));
                let advisories = raw
                    .diagnostics
                    .iter()
                    .filter(|d| {
                        !is_interpreter_blocking_diagnostic(d.diagnostic.clone())
                    })
                    .count();
                assert!(
                    advisories >= 1,
                    "the fixture must raise a non-blocking diagnostic for its absence to mean anything: {:?}",
                    raw.diagnostics
                );
                let refusal =
                    match resolved_graph_from_sources(fixture_sources()) {
                        Err(text) => text,
                        Ok(_) => panic!("a fixture with a blocking diagnostic must refuse"),
                    };
                let lines: Vec<&str> = refusal.lines().collect();
                assert_eq!(lines.first(), Some(&"blocking_diagnostics=1"), "{refusal}");
                let error_lines: Vec<&&str> =
                    lines.iter().filter(|l| l.contains(": error: ")).collect();
                assert_eq!(error_lines.len(), 1, "{refusal}");
                assert!(
                    error_lines[0].starts_with("refusal_count_fixture.dag:")
                        && error_lines[0].contains(": error: [module refusal_count_fixture] "),
                    "the blocker must carry its location and its module: {refusal}"
                );
                assert!(
                    !refusal.contains("effect summary incomplete"),
                    "the advisory must not be printed or counted: {refusal}"
                );
            })
            .expect("failed to spawn thread")
            .join();
        result.expect("one_blocker_is_counted_and_named_and_the_advisory_is_not panicked");
    }
}

#[cfg(test)]
mod entry_resolve_refusal_tests {
    use super::{resolve_entry_with_index_typed, EntryResolveRefusal, ResolveFailure};
    use crate::cli_run::{build_multi_entry_index, try_build_module_index};
    use std::fs;

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = crate::cli_run::workspace_root()
            .join("target")
            .join(format!("entry-refusal-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    /// A refusal that is not a corpus diagnostic (a host budget, assembly attribution, an unreadable
    /// source) reaches the resolver as a plain `String` and must classify as infrastructure: no
    /// observation. Only `ResolveFailure::Diagnostics` is a finding.
    #[test]
    fn an_unclassified_or_budget_refusal_is_infrastructure_and_only_diagnostics_are_findings() {
        let budget =
            ResolveFailure::from("HostBudgetUnreadable: no modeled host memory source".to_string());
        assert!(matches!(
            EntryResolveRefusal::from(budget),
            EntryResolveRefusal::ResolveInfrastructure { .. }
        ));
        assert!(matches!(
            EntryResolveRefusal::from(ResolveFailure::Diagnostics(
                "name 'N' not found".to_string()
            )),
            EntryResolveRefusal::ClosureDiagnostics { .. }
        ));
    }

    #[test]
    fn a_non_file_entry_is_missing_and_an_existing_entry_is_not() {
        let dir = scratch("split");
        fs::write(dir.join("ok.dag"), "module k.ok\nfn base() -> Int { 10 }\n").unwrap();
        fs::write(
            dir.join("bad.dag"),
            "module k.bad\nimport k.ok { zz_no_such_name }\nfn f() -> Int { 1 }\n",
        )
        .unwrap();
        fs::create_dir_all(dir.join("adir.dag")).unwrap();
        let roots = vec![dir.to_string_lossy().to_string()];
        let entry = |n: &str| dir.join(n).to_string_lossy().to_string();

        // (1) A directory named like a `.dag` is an ordinary, user-caused condition that
        // owes a TYPED, located refusal RETURNED to its caller — not std::process::exit
        // from library code. gunbc.design_argument::fail_closed: every path fails with a
        // typed, located diagnostic, and the CLI boundary (build_multi_entry_index) is the
        // only thing that chooses the exit code. A library refusal that exits the process is
        // not a typed refusal — it aborts every co-resident unit test in the harness, which
        // is precisely the defect this replaces.
        let refusal = match try_build_module_index(&roots) {
            Err(refusal) => refusal,
            Ok(_) => panic!(
                "a directory named like a `.dag` must surface as a typed refusal, not abort the process"
            ),
        };
        assert!(
            refusal.contains("directory named like a") && refusal.contains("adir.dag"),
            "the refusal must be located at the offending directory adir.dag, got: {refusal}"
        );

        // (2) With the misnamed directory gone the index builds and the resolver does its
        // job: an entry that is not a module (never a file) did not reach its subject
        // (EntryMissing); an entry that exists is never classified missing, whatever its
        // closure then says (bad.dag's broken closure must not leak into classification).
        fs::remove_dir_all(dir.join("adir.dag")).unwrap();
        let index = build_multi_entry_index(&roots);
        assert!(matches!(
            resolve_entry_with_index_typed(&index, &entry("adir.dag")),
            Err(EntryResolveRefusal::EntryMissing { .. })
        ));
        resolve_entry_with_index_typed(&index, &entry("ok.dag")).expect("valid entry");
        let refusal = resolve_entry_with_index_typed(&index, &entry("bad.dag")).unwrap_err();
        assert!(
            matches!(&refusal, EntryResolveRefusal::ClosureDiagnostics { message }
                if message.contains("bad.dag") && message.contains("zz_no_such_name")),
            "{refusal:?}"
        );
        fs::remove_file(entry("ok.dag")).unwrap();
        assert!(matches!(
            resolve_entry_with_index_typed(&index, &entry("ok.dag")),
            Err(EntryResolveRefusal::EntryMissing { message }) if message.contains("ok.dag")
        ));
        fs::write(entry("late.dag"), "module k.late\nfn f() -> Int { 1 }\n").unwrap();
        assert!(matches!(
            resolve_entry_with_index_typed(&index, &entry("late.dag")),
            Err(EntryResolveRefusal::ResolveInfrastructure { message })
                if message.contains("late.dag") && message.contains("no provenance")
        ));
        let _ = fs::remove_dir_all(&dir);
    }
}

/// One acquired provider's closure, built from the source the index already holds: the same import
/// walk and reference fixpoint an entry's closure takes, so no byte is read from disk and no read can
/// fail. Shared by the resolve core's acquisition step and the entry compile's closure.
pub(crate) fn provider_closure_of(
    index: &MultiEntryIndex,
    module: &str,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, super::provider_acquire::ClosureOfError> {
    let provider = index
        .source_files
        .get(module)
        .cloned()
        .ok_or(super::provider_acquire::ClosureOfError::OutsideIndex)?;
    let walked = resolve_transitively(provider, index)
        .map_err(super::provider_acquire::ClosureOfError::Closure)?;
    extend_sources_to_both_closure_fixpoint(walked, index)
        .map_err(super::provider_acquire::ClosureOfError::Closure)
}

#[cfg(test)]
mod sc267_reference_walker_twin_tests {
    use super::parsed_file_references_in_tree;
    use crate::v1_std_core::{
        make_expr_node, newline_index_from_chars, Connective, ExprData, Node,
        NodeOccurrenceIdentity, SourceSpan,
    };
    use std::rc::Rc;

    fn synthetic_span() -> Rc<SourceSpan> {
        Rc::new(SourceSpan {
            file: "<synthetic>".to_string(),
            start: 0,
            end: 0,
        })
    }

    fn base_node(name: &str) -> Node {
        let base = make_expr_node(
            Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic),
            Rc::new(ExprData::NoExprData),
            Rc::new(im::Vector::new()),
            None,
            synthetic_span(),
        );
        Node {
            name: name.to_string(),
            connective: Connective::NoConnective,
            ..(*base).clone()
        }
    }

    fn tree_with_unnamed_param_declaration() -> Rc<Node> {
        let declaration = Rc::new(Node {
            params: Rc::new(vec![Rc::new(base_node(""))].into_iter().collect()),
            ..base_node("badd")
        });
        Rc::new(Node {
            children: Rc::new(vec![declaration].into_iter().collect()),
            ..base_node("file")
        })
    }

    // RED twin for the located binder refusal (namespace-reference-derived-closure loader
    // hardening, still-cat-267). At base the walker answers the bare category word
    // 'binder-refusal', losing both the file and the binder; the refusal must NAME them.
    #[test]
    fn walker_refusal_names_the_file_and_the_binder() {
        let tree = tree_with_unnamed_param_declaration();
        let lines = newline_index_from_chars(
            "bail.demo".to_string(),
            Rc::new(vec![0i64].into_iter().collect()),
        );
        let result = parsed_file_references_in_tree("bail.demo", &mut |_| true, &tree, &lines);
        let Err(cause) = result else {
            panic!("the collector must refuse a declaration parameter carrying no name");
        };
        assert!(
            cause.contains("bail.demo"),
            "refusal must name the file, got: {cause}"
        );
        assert!(
            cause.contains("unsupported binder syntax") && cause.contains("parameter"),
            "refusal must name the binder, got: {cause}"
        );
    }
}
