use super::demand_acquire::{
    read_set_collect_begin, read_set_collect_take, with_read_facts, CustomRootDuplicate,
    DemandAcquisition,
};
use super::{
    load_program, run_claim_route, witness_layer_roots, workspace_root, ClaimMemberOutcome,
    ClaimOutcome, ClaimSelectionScope, EntrySession, LoadRoute, LoadedProgram, ProgramEntry,
};
use crate::v1_compiler_compile::SourceFile;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static FIXTURE: AtomicUsize = AtomicUsize::new(0);
static COLLECTOR: Mutex<()> = Mutex::new(());

struct Package {
    dir: PathBuf,
    module: String,
    store: PathBuf,
}

impl Package {
    fn create(stem: &str) -> Self {
        let name = format!(
            "{stem}_{}_{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        );
        let dir = workspace_root().join("dag/test/claim").join(&name);
        std::fs::create_dir(&dir).expect("fixture package");
        let store = std::env::temp_dir().join(format!("gunbc-load-route-{name}"));
        std::fs::create_dir_all(&store).expect("fixture store");
        Package {
            dir,
            module: format!("test.claim.{name}"),
            store,
        }
    }

    fn write(&self, file: &str, body: String) {
        std::fs::write(self.dir.join(file), body).expect("fixture source");
    }

    fn shared(&self, value: i64) {
        self.write(
            "shared.dag",
            format!(
                "module {}.shared\n\nfn base() -> Int {{ {value} }}\n",
                self.module
            ),
        );
    }

    fn consumer(&self, stem: &str) {
        self.write(
            &format!("{stem}.dag"),
            format!(
                "module {m}.{stem}\nimport {m}.shared {{ base }}\n\ntest fn {stem}_holds() -> Bool {{\n  base() > 0\n}}\n",
                m = self.module
            ),
        );
    }

    fn rel(&self, file: &str) -> String {
        self.dir
            .join(file)
            .strip_prefix(workspace_root())
            .expect("under the workspace")
            .to_string_lossy()
            .replace('\\', "/")
    }

    fn source(&self, stem: &str) -> (String, Rc<SourceFile>) {
        let file = format!("{stem}.dag");
        let content = std::fs::read_to_string(self.dir.join(&file)).expect("fixture source");
        (
            format!("{}.{stem}", self.module),
            Rc::new(SourceFile {
                path: self.rel(&file),
                content,
            }),
        )
    }
}

impl Drop for Package {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
        let _ = std::fs::remove_dir_all(&self.store);
    }
}

fn enter_workspace() -> Vec<String> {
    std::env::set_current_dir(workspace_root()).expect("enter workspace");
    witness_layer_roots()
}

fn load_in(
    session: &EntrySession<'_>,
    package: &Package,
    stem: &str,
    store: Option<&Path>,
) -> LoadedProgram {
    let (module, source) = package.source(stem);
    let functions = vec![format!("{stem}_holds")];
    load_program(
        session,
        ProgramEntry::Read {
            module: &module,
            source: &source,
        },
        &functions,
        store,
        &workspace_root(),
    )
    .unwrap_or_else(|refusal| panic!("{stem} must load: {refusal}"))
}

fn stored(loaded: &LoadedProgram) -> bool {
    matches!(loaded.route, LoadRoute::Stored { .. })
}

#[test]
fn a_cold_and_a_warm_load_name_one_subject_on_both_commands() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_subject");
    package.shared(7);
    package.consumer("a");
    let store = Some(package.store.as_path());

    let first = DemandAcquisition::for_claims(&roots).expect("claim session");
    let cold = load_in(&EntrySession::shared(&first), &package, "a", store);
    assert!(!stored(&cold), "the first load resolves");

    let second = DemandAcquisition::for_claims(&roots).expect("claim session");
    let warm = load_in(&EntrySession::shared(&second), &package, "a", store);
    assert!(stored(&warm), "the second load is served by the store");
    assert_eq!(cold.subject, warm.subject);

    let unstored = load_in(&EntrySession::shared(&second), &package, "a", None);
    assert_eq!(cold.subject, unstored.subject);
    for loaded in [&cold, &warm, &unstored] {
        for module in loaded.graph.modules.iter() {
            assert!(module.type_env_cache.str_bindings.is_empty());
            assert!(module.type_env_cache.deps_map.is_empty());
            assert!(module.interface.cache.str_bindings.is_empty());
            assert!(module.interface.cache.deps_map.is_empty());
            assert!(module.interface.env.str_bindings.is_empty());
            assert!(module.interface.env.ancestry_str_bindings.is_empty());
            assert!(module.interface.summary.exports.is_empty());
            assert!(module.occurrence_transport.is_none());
        }
    }

    let run_route = load_program(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&package.rel("a.dag")),
        &["a_holds".to_string()],
        store,
        &workspace_root(),
    )
    .expect("gunbc run loads the same entry");
    assert!(
        !stored(&run_route),
        "a program another session admission stored is not served to this one"
    );
    assert_eq!(cold.subject, run_route.subject);
}

#[test]
fn an_edit_to_a_shared_dependency_invalidates_every_entry_that_reads_it() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_invalidate");
    package.shared(7);
    package.consumer("a");
    package.consumer("b");
    let store = Some(package.store.as_path());

    let cold = DemandAcquisition::for_claims(&roots).expect("claim session");
    let session = EntrySession::shared(&cold);
    let a0 = load_in(&session, &package, "a", store);
    let b0 = load_in(&session, &package, "b", store);

    let unchanged = DemandAcquisition::for_claims(&roots).expect("claim session");
    let session = EntrySession::shared(&unchanged);
    assert!(stored(&load_in(&session, &package, "a", store)));
    assert!(stored(&load_in(&session, &package, "b", store)));

    package.shared(8);
    let edited = DemandAcquisition::for_claims(&roots).expect("claim session");
    let session = EntrySession::shared(&edited);
    let a1 = load_in(&session, &package, "a", store);
    let b1 = load_in(&session, &package, "b", store);
    assert!(
        !stored(&a1),
        "a reads the edited module and must resolve again"
    );
    assert!(
        !stored(&b1),
        "b reads the edited module and must resolve again"
    );
    assert_ne!(a0.subject, a1.subject);
    assert_ne!(b0.subject, b1.subject);
}

#[test]
fn an_entry_loaded_after_another_in_one_session_records_what_it_reads_alone() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_reads");
    package.shared(7);
    package.consumer("a");
    package.consumer("b");

    let alone = DemandAcquisition::for_claims(&roots).expect("claim session");
    read_set_collect_begin();
    let _ = load_in(&EntrySession::shared(&alone), &package, "b", None);
    let read_alone = read_set_collect_take().expect("collected");

    let shared = DemandAcquisition::for_claims(&roots).expect("claim session");
    let session = EntrySession::shared(&shared);
    let _ = load_in(&session, &package, "a", None);
    read_set_collect_begin();
    let _ = load_in(&session, &package, "b", None);
    let read_second = read_set_collect_take().expect("collected");

    assert!(
        read_alone
            .facts
            .contains(&("file".to_string(), package.rel("shared.dag"))),
        "{read_alone:?}"
    );
    assert_eq!(read_alone, read_second);
}

#[test]
fn an_entry_that_does_not_resolve_keeps_its_own_refusal_cold_and_warm() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_refusal");
    package.shared(7);
    package.consumer("a");
    package.write(
        "broken.dag",
        format!(
            "module {}.broken\n\ntest fn broken_holds() -> Bool {{\n  zz_nothing_binds_this() > 0\n}}\n",
            package.module
        ),
    );
    let scope = ClaimSelectionScope {
        module_segments: package.module.split('.').map(str::to_string).collect(),
        beneath: true,
    };
    let outcomes = || {
        let mut members = run_claim_route(
            &roots,
            std::slice::from_ref(&scope),
            &|_| true,
            &|_, _| true,
            crate::v1_interpreter::ExecutionMode::Hermetic,
            None,
            Some(package.store.as_path()),
        )
        .expect("the route reaches every entry");
        members.sort_by(|x, y| x.function.cmp(&y.function));
        members
            .into_iter()
            .map(|m| {
                let outcome = match m.outcome {
                    ClaimMemberOutcome::Evaluated(ClaimOutcome::Pass) => "held".to_string(),
                    ClaimMemberOutcome::Evaluated(other) => format!("{other:?}"),
                    ClaimMemberOutcome::Unresolved(refusal) => refusal.kind().to_string(),
                };
                (m.function, outcome)
            })
            .collect::<Vec<_>>()
    };
    let expected = vec![
        ("a_holds".to_string(), "held".to_string()),
        ("broken_holds".to_string(), "ClosureDiagnostics".to_string()),
    ];
    assert_eq!(outcomes(), expected, "cold");
    assert_eq!(outcomes(), expected, "warm");
}

#[test]
fn a_warm_load_records_what_the_cold_load_of_its_program_read() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let provider = Package::create("zz_load_provider");
    provider.shared(7);
    let package = Package::create("zz_load_replay");
    package.write(
        "a.dag",
        format!(
            "module {}.a\nimport {}.shared {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            package.module, provider.module
        ),
    );
    let store = Some(package.store.as_path());

    let first = DemandAcquisition::for_claims(&roots).expect("claim session");
    let (cold, cold_reads) =
        with_read_facts(|| load_in(&EntrySession::shared(&first), &package, "a", store));
    let second = DemandAcquisition::for_claims(&roots).expect("claim session");
    let (warm, warm_reads) =
        with_read_facts(|| load_in(&EntrySession::shared(&second), &package, "a", store));

    assert!(!stored(&cold) && stored(&warm));
    assert!(
        warm_reads
            .facts
            .contains(&("file".to_string(), provider.rel("shared.dag"))),
        "{warm_reads:?}"
    );
    assert_eq!(cold_reads.facts, warm_reads.facts);
}

#[test]
fn a_listing_that_moves_after_its_session_read_it_is_not_published() {
    a_census_that_moves_after_its_session_read_it_is_not_published("listing", None, "shared.dag");
}

#[test]
fn a_file_rewritten_after_its_session_read_it_is_not_published() {
    a_census_that_moves_after_its_session_read_it_is_not_published(
        "rewrite",
        Some("module zz_load_rewrite_unrelated.shadow\n\nfn other() -> Int { 1 }\n"),
        "shadow.dag",
    );
}

fn a_census_that_moves_after_its_session_read_it_is_not_published(
    label: &str,
    before: Option<&str>,
    moved: &str,
) {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let package = Package::create(&format!("zz_load_{label}"));
    package.shared(7);
    package.consumer("a");
    let custom_rel = format!(
        "target/zz_load_{label}_custom_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let custom = workspace_root().join(&custom_rel);
    std::fs::create_dir_all(&custom).expect("custom root");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _custom = Remove(custom.clone());
    if let Some(before) = before {
        std::fs::write(custom.join(moved), before).expect("unrelated module");
    }
    roots.push(custom_rel);
    let store = Some(package.store.as_path());

    let session =
        DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).expect("run session");
    std::fs::write(
        custom.join(moved),
        format!(
            "module {}.shared\n\nfn base() -> Int {{ 9 }}\n",
            package.module
        ),
    )
    .expect("duplicate provider");
    let first = load_in(&EntrySession::shared(&session), &package, "a", store);
    assert!(!stored(&first));

    let after = load_program(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&package.rel("a.dag")),
        &["a_holds".to_string()],
        store,
        &workspace_root(),
    );
    match after {
        Err(refusal) => assert!(
            refusal.to_string().contains("declared in both"),
            "{refusal}"
        ),
        Ok(loaded) => panic!(
            "the duplicate must refuse, not load (stored: {})",
            stored(&loaded)
        ),
    }
}

#[test]
fn a_rewritten_referent_of_a_linked_source_is_not_served_from_the_store() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let package = Package::create("zz_load_referent");
    package.shared(7);
    package.consumer("a");
    let custom_rel = format!(
        "target/zz_load_referent_custom_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let custom = workspace_root().join(&custom_rel);
    std::fs::create_dir_all(&custom).expect("custom root");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _custom = Remove(custom.clone());
    std::fs::write(
        custom.join("shadow.txt"),
        "module zz_load_referent_unrelated.shadow\n\nfn other() -> Int { 1 }\n",
    )
    .expect("referent");
    std::os::unix::fs::symlink("shadow.txt", custom.join("shadow.dag")).expect("link");
    roots.push(custom_rel);
    let store = Some(package.store.as_path());

    let load = |roots: &[String]| {
        load_program(
            &EntrySession::per_entry(roots),
            ProgramEntry::Path(&package.rel("a.dag")),
            &["a_holds".to_string()],
            store,
            &workspace_root(),
        )
    };
    let cold = load(&roots).expect("the unrelated module loads");
    let warm = load(&roots).expect("the unrelated module loads again");
    assert!(
        !stored(&cold) && stored(&warm),
        "the program is published and served"
    );

    std::fs::write(
        custom.join("shadow.txt"),
        format!(
            "module {}.shared\n\nfn base() -> Int {{ 9 }}\n",
            package.module
        ),
    )
    .expect("duplicate provider");
    match load(&roots) {
        Err(refusal) => assert!(
            refusal.to_string().contains("declared in both"),
            "{refusal}"
        ),
        Ok(loaded) => panic!(
            "the duplicate must refuse, not load (stored: {})",
            stored(&loaded)
        ),
    }
}

/// One rule guards every route to the recorder: a read whose real path cannot be written
/// losslessly as a key -- a backslash the fold would turn into a separator, a line break a
/// manifest line cannot hold, a name that is not UTF-8 -- marks the read set publishable by
/// nothing, with the path as its reason. The run goes on cold; the store answers nothing it did
/// not key. The three controls below are the reviewer's three counterexamples, each cold and
/// warm, plus the carriage-return boundary at the recorder.
#[test]
fn a_census_read_of_a_backslash_name_is_refused_where_the_walk_hands_it_out() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let package = Package::create("zz_load_foldcensus");
    package.shared(7);
    package.consumer("a");
    let custom_rel = format!(
        "target/zz_load_foldcensus_custom_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let custom = workspace_root().join(&custom_rel);
    std::fs::create_dir_all(custom.join("we")).expect("the directory the folded key leads to");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _custom = Remove(custom.clone());
    let unrelated = format!("cust_probe_foldcensus_{}_{}.m", std::process::id(), 0);
    let bytes = format!("module {unrelated}\n\nfn other() -> Int {{ 1 }}\n");
    std::fs::write(custom.join("we\\ird.txt"), &bytes)
        .expect("the file whose own name carries a backslash");
    std::fs::write(custom.join("we").join("ird.txt"), &bytes)
        .expect("the other file, the one the folded key names, same bytes");
    std::os::unix::fs::symlink("we\\ird.txt", custom.join("shadow.dag"))
        .expect("the link carries the backslash file's bytes");
    roots.push(custom_rel);
    let store = Some(package.store.as_path());
    let load = || {
        load_program(
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(&package.rel("a.dag")),
            &["a_holds".to_string()],
            store,
            &workspace_root(),
        )
    };
    // REFUSED WHERE IT ENTERS: the walk admits no name the key cannot hold, so the census never
    // opens the backslash file -- neither cold nor warm, and no duplicate can ever form.
    for round in 0..2 {
        match load() {
            Err(refusal) => {
                let said = refusal.to_string();
                assert!(
                    said.contains("we\\ird.txt") && said.contains("refuses"),
                    "round {round}: the census admitted the backslash name instead of refusing \
                     it where the walk hands it out: {said}"
                );
            }
            Ok(loaded) => panic!(
                "FOLD_CENSUS_REFUSED: round {round} loaded although the census holds a name the \
                 key cannot write (stored: {})",
                stored(&loaded)
            ),
        }
    }
    assert_eq!(
        store_program_records(package.store.as_path()),
        0,
        "the refused census published nothing"
    );
}

#[test]
fn a_module_linked_through_a_backslash_named_directory_is_refused_at_the_link() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let package = Package::create("zz_load_folddir");
    let provider = cust_name("folddir");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {p} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module,
            p = provider
        ),
    );
    // The reviewer's layout: the walked root B holds ONLY p.dag, a file link to
    // X/we/ird/p.dag. X lies outside every source root; X/we/ird is a directory link
    // to X/we\ird. So the file actually opened always carries the backslash directory
    // in its real path, while the walked spelling never shows it.
    let tag = format!(
        "{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let outside_rel = format!("target/zz_load_folddir_x_{tag}");
    let outside = workspace_root().join(&outside_rel);
    let root_b_rel = format!("target/zz_load_folddir_b_{tag}");
    let root_b = workspace_root().join(&root_b_rel);
    std::fs::create_dir_all(outside.join("we\\ird")).expect("the directory named with a backslash");
    std::fs::create_dir_all(&root_b).expect("the walked root");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _outside = Remove(outside.clone());
    let _root_b = Remove(root_b.clone());
    let bytes = format!("module {provider}\n\nfn base() -> Int {{ 3 }}\n");
    std::fs::write(outside.join("we\\ird").join("p.dag"), &bytes).expect("the real referent");
    std::fs::create_dir_all(outside.join("we")).expect("the directory holding the walked link");
    std::os::unix::fs::symlink(outside.join("we\\ird"), outside.join("we").join("ird"))
        .expect("X/we/ird is a directory link to the backslash directory");
    std::os::unix::fs::symlink(
        outside.join("we").join("ird").join("p.dag"),
        root_b.join("p.dag"),
    )
    .expect("root B holds only the file link into the walked link");
    roots.push(root_b_rel);
    let store = Some(package.store.as_path());
    let load = || {
        load_program(
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(&package.rel("a.dag")),
            &["a_holds".to_string()],
            store,
            &workspace_root(),
        )
    };
    match load() {
        Err(refusal) => {
            let said = refusal.to_string();
            assert!(
                said.contains("we\\ird") && said.contains("refuses"),
                "FOLD_DIR_NOT_REFUSED: the walk admitted a file whose real path carries the \
                 backslash directory instead of refusing it by name: {said}"
            );
        }
        Ok(loaded) => panic!(
            "FOLD_DIR_PUBLISHED: the provider's real path carries a backslash directory, so its \
             key names another file than the one opened (stored={})",
            stored(&loaded)
        ),
    }
    // The swap: the walked directory link is replaced by a real directory holding the
    // OLD bytes, and the real backslash directory's file is edited away from them.
    std::fs::remove_file(outside.join("we").join("ird")).expect("the walked link goes");
    std::fs::create_dir_all(outside.join("we").join("ird"))
        .expect("the replaced directory takes its place");
    std::fs::write(outside.join("we").join("ird").join("p.dag"), &bytes)
        .expect("the replaced directory holds the old bytes");
    std::fs::write(
        outside.join("we\\ird").join("p.dag"),
        format!("module {provider}\n\nfn base() -> Int {{ 4 }}\n"),
    )
    .expect("the actual referent is edited");
    let second = load();
    // The empty store answers the same tree on the same route: whatever the census answers,
    // the warm route may answer nothing else and may not keep bytes it did not read.
    std::fs::remove_dir_all(package.store.as_path()).expect("the store is emptied");
    std::fs::create_dir_all(package.store.as_path()).expect("the empty store is in place");
    let fresh = load();
    match (&second, &fresh) {
        (Ok(a), Ok(b)) => assert_eq!(
            stored(a),
            stored(b),
            "the warm route served what a cold resolve of the same tree does not"
        ),
        (Err(a), Err(b)) => assert_eq!(
            a.to_string(),
            b.to_string(),
            "the warm route refused differently than a cold resolve of the same tree"
        ),
        _ => panic!(
            "the warm route and the cold route answer differently: second {} fresh {}",
            if second.is_ok() { "Ok" } else { "Err" },
            if fresh.is_ok() { "Ok" } else { "Err" },
        ),
    }
}

#[test]
fn an_entry_named_with_a_backslash_is_refused_before_the_store() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_foldentry");
    let entry_body = format!(
        "module {m}\n\ntest fn a_holds() -> Bool {{\n  true\n}}\n",
        m = package.module
    );
    std::fs::create_dir_all(package.dir.join("pkg")).expect("the entry's package directory");
    std::fs::write(package.dir.join("pkg").join("a\\b.dag"), &entry_body)
        .expect("the entry, its own name carrying a backslash");
    std::fs::create_dir_all(package.dir.join("pkg").join("a"))
        .expect("the directory the key names");
    std::fs::write(package.dir.join("pkg").join("a").join("b.dag"), &entry_body)
        .expect("the other file, same bytes, the one the folded key names");
    let entry_rel = package
        .dir
        .join("pkg")
        .join("a\\b.dag")
        .strip_prefix(workspace_root())
        .expect("under the workspace")
        .to_string_lossy()
        .into_owned();
    let functions = ["a_holds".to_string()];
    let load = || {
        load_program(
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(&entry_rel),
            &functions,
            Some(package.store.as_path()),
            &workspace_root(),
        )
    };
    match load() {
        Err(refusal) => {
            let said = refusal.to_string();
            assert!(
                said.contains("the entry cannot be loaded") && said.contains("a\\b.dag"),
                "FOLD_ENTRY_NOT_REFUSED: the load admitted the entry whose own name the key folds \
                 instead of refusing it, by name, before the store: {said}"
            );
        }
        Ok(loaded) => panic!(
            "FOLD_ENTRY_PUBLISHED: the entry was recorded under the OTHER file's name, so its \
             deletion could hide behind that file (stored={})",
            stored(&loaded)
        ),
    }
    std::fs::remove_file(package.dir.join("pkg").join("a\\b.dag")).expect("the entry is deleted");
    match load() {
        Err(refusal) => {
            let said = refusal.to_string();
            println!("OBSERVED {said}");
            assert!(
                !said.to_lowercase().contains("corrupt"),
                "the deletion refuses cold, not from a corrupt store: {said}"
            );
        }
        Ok(loaded) => panic!(
            "the store served an entry that no longer exists, recorded under the file that still \
             does (stored: {})",
            stored(&loaded)
        ),
    }
}

#[test]
fn a_replayed_read_set_cannot_publish_after_the_cache_forgets_the_odd_name_mark() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let _roots = enter_workspace();
    let tree = TempTree::create("replaymark");
    let pkg = tree.path().join("pkg");
    std::fs::create_dir_all(&pkg).expect("the package directory");
    let bytes = "module probe.replaymark\n\nfn carried() -> Int { 7 }\n";
    let odd = pkg.join("we\\ird.dag");
    std::fs::write(&odd, bytes).expect("the file whose name the key folds");
    std::fs::create_dir_all(pkg.join("we")).expect("the sibling's directory");
    std::fs::write(pkg.join("we/ird.dag"), bytes)
        .expect("the other file, the one the folded key names, same bytes");
    let folded = super::module_index_path_key(&odd);
    let ((), marked) = super::demand_acquire::with_read_facts(|| {
        super::demand_acquire::read_set_record_consumed(&odd, &folded, bytes);
    });
    // A cache hit replays the set into a fresh frame, as the warm route does. The mark is part
    // of the set: the replay must carry it, or the replay publishes after forgetting it.
    let ((), replayed) = super::demand_acquire::with_read_facts(|| {
        super::demand_acquire::read_set_replay(&marked);
    });
    match super::resolved_program_store::observe_read_set(
        &workspace_root(),
        &replayed,
        &im::HashMap::new(),
    ) {
        Ok(facts) => panic!(
            "REPLAY_LOST_MARK: {} facts published from the replayed set, although its first read \
             could key no file losslessly",
            facts.len()
        ),
        Err(cause) => assert!(
            cause.contains("we\\ird.dag"),
            "the refusal names the first odd path as its reason: {cause}"
        ),
    }
}

#[test]
fn a_resolve_of_an_odd_name_refuses_and_keeps_the_next_resolve_publishing() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let odd_package = Package::create("zz_load_markfirst");
    odd_package.shared(7);
    odd_package.consumer("a");
    let custom_rel = format!(
        "target/zz_load_markfirst_custom_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let custom = workspace_root().join(&custom_rel);
    std::fs::create_dir_all(&custom).expect("custom root");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _custom = Remove(custom.clone());
    // The clean resolve's roots: the odd-name directory belongs to the FIRST resolve only.
    let roots_clean = roots.clone();
    let unrelated = cust_name("markfirst");
    std::fs::write(
        custom.join("we\\ird.dag"),
        format!("module {unrelated}\n\nfn other() -> Int {{ 1 }}\n"),
    )
    .expect("the census read whose own name the key folds");
    roots.push(custom_rel);
    let first = load_program(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&odd_package.rel("a.dag")),
        &["a_holds".to_string()],
        Some(odd_package.store.as_path()),
        &workspace_root(),
    );
    let said = match first {
        Ok(_) => panic!(
            "the census holds a name the key cannot write; the resolve must refuse it by name"
        ),
        Err(refusal) => refusal.to_string(),
    };
    assert!(
        said.contains("we\\ird.dag") && said.contains("refuses"),
        "the odd name was not refused where the walk hands it out: {said}"
    );
    assert_eq!(
        store_program_records(odd_package.store.as_path()),
        0,
        "the refused resolve published nothing"
    );
    // The next resolve of the same process, clean tree of its own: it loses nothing.
    let clean_package = Package::create("zz_load_marksecond");
    clean_package.shared(7);
    clean_package.consumer("b");
    let second = load_program(
        &EntrySession::per_entry(&roots_clean),
        ProgramEntry::Path(&clean_package.rel("b.dag")),
        &["b_holds".to_string()],
        Some(clean_package.store.as_path()),
        &workspace_root(),
    )
    .expect("the clean entry resolves");
    assert!(
        !stored(&second) && store_program_records(clean_package.store.as_path()) > 0,
        "NEXT_RESOLVE_BLOCKED: the odd name of the previous resolve kept this process's clean \
         resolve from publishing (stored={}, records={})",
        stored(&second),
        store_program_records(clean_package.store.as_path())
    );
    // Publishing happened: the same load, answered again, comes from the store.
    let third = load_program(
        &EntrySession::per_entry(&roots_clean),
        ProgramEntry::Path(&clean_package.rel("b.dag")),
        &["b_holds".to_string()],
        Some(clean_package.store.as_path()),
        &workspace_root(),
    )
    .expect("the clean entry resolves again");
    assert!(stored(&third), "the clean program replays from the store");
}

#[test]
fn a_recorded_name_that_is_not_valid_utf8_publishes_nothing() {
    use std::os::unix::ffi::OsStrExt;
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let _roots = enter_workspace();
    let tree = TempTree::create("notutf8");
    let pkg = tree.path().join("pkg");
    std::fs::create_dir_all(&pkg).expect("the package directory");
    let bytes = "module probe.notutf8\n\nfn carried() -> Int { 7 }\n";
    let odd = pkg.join(std::ffi::OsStr::from_bytes(b"we\xffird.dag"));
    std::fs::write(&odd, bytes).expect("the file whose name is not valid UTF-8");
    std::fs::write(pkg.join("we\u{FFFD}ird.dag"), bytes)
        .expect("the other file, the one the lossy-folded key names, same bytes");
    let folded = super::module_index_path_key(&odd);
    let ((), reads) = super::demand_acquire::with_read_facts(|| {
        super::demand_acquire::read_set_record_consumed(&odd, &folded, bytes);
    });
    match super::resolved_program_store::observe_read_set(
        &workspace_root(),
        &reads,
        &im::HashMap::new(),
    ) {
        Ok(facts) => panic!(
            "NOT_UTF8_PUBLISHED: {} facts published from a read whose name cannot key a file, so \
             to_string_lossy turned it into another file's name",
            facts.len()
        ),
        Err(cause) => {
            println!("OBSERVED {cause}");
            assert!(
                cause.contains("ird.dag"),
                "the refusal names the path it could not key: {cause}"
            );
        }
    }
}

#[test]
fn a_module_linked_to_a_carriage_returned_name_is_refused_at_the_walk() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let mut roots = enter_workspace();
    let package = Package::create("zz_load_crinname");
    package.shared(7);
    package.consumer("a");
    let custom_rel = format!(
        "target/zz_load_crinname_custom_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let custom = workspace_root().join(&custom_rel);
    std::fs::create_dir_all(&custom).expect("custom root");
    struct Remove(PathBuf);
    impl Drop for Remove {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _custom = Remove(custom.clone());
    let unrelated = format!(
        "cust_probe_crinname_{}_{}.m",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    std::fs::write(
        custom.join("weird.txt\r"),
        format!("module {unrelated}\n\nfn other() -> Int {{ 1 }}\n"),
    )
    .expect("the referent whose name ends in a carriage return");
    std::os::unix::fs::symlink("weird.txt\r", custom.join("odd.dag"))
        .expect("the walked .dag is a link to the carriage-returned name");
    roots.push(custom_rel);
    let store = Some(package.store.as_path());
    let load = || {
        load_program(
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(&package.rel("a.dag")),
            &["a_holds".to_string()],
            store,
            &workspace_root(),
        )
    };
    // REFUSED WHERE IT ENTERS: the walk hands out the walked .dag, its link target carries a
    // line break a manifest line cannot hold, so the census refuses by name before opening
    // anything -- neither cold nor warm, and the store stays unwritten.
    for round in 0..2 {
        match load() {
            Err(refusal) => {
                let said = refusal.to_string();
                assert!(
                    said.contains("weird.txt") && said.contains("refuses"),
                    "round {round}: the walk admitted the carriage-returned link target instead \
                     of refusing it by name: {said}"
                );
            }
            Ok(loaded) => panic!(
                "CR_REFUSED: round {round} loaded although the census holds a name the key cannot \
                 write (stored: {})",
                stored(&loaded)
            ),
        }
    }
    assert_eq!(
        store_program_records(package.store.as_path()),
        0,
        "the refused walk published nothing"
    );
}

fn cust_name(role: &str) -> String {
    format!(
        "cust_probe_{role}_{}_{}.m",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    )
}

struct TempTree(PathBuf);

impl TempTree {
    fn create(tag: &str) -> Self {
        let parent = workspace_root().join("target");
        std::fs::create_dir_all(&parent).expect("temp tree parent");
        let dir = loop {
            let candidate = parent.join(format!(
                "gunbc-load-{tag}-{}-{}",
                std::process::id(),
                FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&candidate) {
                Ok(()) => break candidate,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("temp tree: {e}"),
            }
        };
        Self(dir)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn load_with(
    session: &EntrySession<'_>,
    entry: ProgramEntry<'_>,
    functions: &[String],
    store: Option<&Path>,
) -> Result<LoadedProgram, super::LoadEntryRefusal> {
    load_program(session, entry, functions, store, &workspace_root())
}

#[test]
fn a_provider_admitted_only_by_its_located_directory_misses_the_store_when_that_directory_moves() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_contain");
    let tree = TempTree::create("contain");
    let corpus = tree.path().join("corpus");
    let provider_dir = corpus.join("fixture");
    std::fs::create_dir_all(&provider_dir).expect("the provider's directory under the corpus");
    let provider = cust_name("hold");
    let body = format!("module {provider}\n\nfn base() -> Int {{ 3 }}\n");
    std::fs::write(provider_dir.join(format!("{provider}.dag")), &body).expect("provider bytes");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {provider} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(corpus.to_string_lossy().into_owned());

    let first = EntrySession::per_entry(&all);
    let cold = load_with(
        &first,
        ProgramEntry::Path(&package.rel("a.dag")),
        &["a_holds".to_string()],
        Some(package.store.as_path()),
    )
    .expect("the provider lies at a located path under the corpus, so the entry resolves");
    assert!(!stored(&cold), "the first load resolves");

    let second = EntrySession::per_entry(&all);
    let warm = load_with(
        &second,
        ProgramEntry::Path(&package.rel("a.dag")),
        &["a_holds".to_string()],
        Some(package.store.as_path()),
    )
    .expect("the store serves the same tree");
    assert!(stored(&warm), "the second load is served by the store");

    let outside = tree.path().join("outside");
    std::fs::create_dir_all(&outside).expect("the directory no root names");
    std::fs::rename(
        provider_dir.join(format!("{provider}.dag")),
        outside.join(format!("{provider}.dag")),
    )
    .expect("the provider's bytes move out, unchanged");
    std::fs::remove_dir(&provider_dir).expect("the directory leaves");
    std::os::unix::fs::symlink(&outside, &provider_dir).expect("the directory becomes a link out");

    let acquirer = DemandAcquisition::for_entry(&all, CustomRootDuplicate::Refuse)
        .expect("the corpus is a run's worth of custom roots");
    let cold_again = acquirer
        .read(&provider)
        .expect("asking a root that no longer holds the provider is not an error");
    assert!(
        cold_again.is_none(),
        "the cold acquisition must refuse a provider whose located directory resolves outside every root"
    );
    let third = EntrySession::per_entry(&all);
    let warm_again = load_with(
        &third,
        ProgramEntry::Path(&package.rel("a.dag")),
        &["a_holds".to_string()],
        Some(package.store.as_path()),
    );
    match warm_again {
        Err(refusal) => {
            let said = refusal.to_string();
            assert!(
                matches!(
                    &refusal,
                    super::LoadEntryRefusal::Resolve(
                        super::entry_resolve::EntryResolveRefusal::ClosureDiagnostics { .. }
                    )
                ),
                "the refusal must be the closure's own finding, not the store's, not an account \
                 mismatch and not infrastructure (which is no observation, not a finding): {said}"
            );
            let entry_module = format!("{}.a", package.module);
            assert!(
                said.contains(
                    format!(
                        "unresolved import: module '{provider}' not found (imported by \
                         '{entry_module}')"
                    )
                    .as_str()
                ),
                "the refusal must be THIS entry's unresolved import of THIS provider, naming the \
                 provider's whole module and the importing module: {said}"
            );
        }
        Ok(loaded) => panic!(
            "the store served a provider the cold acquisition refuses: the containment dependency \
             of the located directory is missing from the read set (stored: {})",
            stored(&loaded)
        ),
    }
}

#[test]
fn a_module_reached_through_a_file_link_publishes_and_replays_warm_and_re_resolves_when_the_link_or_its_bytes_move(
) {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_linkchain");
    let tree = TempTree::create("linkchain");
    let root_b = tree.path().join("B");
    let outside = tree.path().join("outside");
    std::fs::create_dir_all(&root_b).expect("the root that names the file");
    std::fs::create_dir_all(&outside).expect("the directory no root names");
    let provider = cust_name("linkchain");
    let referent = outside.join(format!("{provider}.dag"));
    let body = format!("module {provider}\n\nfn base() -> Int {{ 3 }}\n");
    std::fs::write(&referent, &body).expect("the referent's bytes");
    std::os::unix::fs::symlink(&referent, root_b.join("p.dag"))
        .expect("the root holds the file only as a link to the referent");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {provider} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(root_b.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let entry = || ProgramEntry::Path(&entry_rel);
    let functions = ["a_holds".to_string()];

    let first = EntrySession::per_entry(&all);
    let cold = load_with(&first, entry(), &functions, Some(package.store.as_path()))
        .expect("the entry resolves: the root names the file, wherever its bytes live");
    assert!(!stored(&cold), "the first load resolves");

    let second = EntrySession::per_entry(&all);
    let warm = load_with(&second, entry(), &functions, Some(package.store.as_path()))
        .expect("the store serves the same unchanged tree");
    assert!(
        stored(&warm),
        "containment is one decision about the located spelling, so an unchanged tree publishes and \
         replays warm; the referent's own directory is no second decision"
    );

    // The referent's bytes change. The address of a stored program is (scope, closure) and the
    // closure carries the bytes the resolve read, so the old program is not served for new bytes:
    // the store misses, resolves afresh, and the answer is the changed referent's.
    std::fs::write(
        &referent,
        format!("module {provider}\n\nfn base() -> Int {{ 4 }}\n"),
    )
    .expect("the referent's bytes change");
    let third = EntrySession::per_entry(&all);
    let changed = load_with(&third, entry(), &functions, Some(package.store.as_path()))
        .expect("the entry still resolves: the root names the file and the referent holds it");
    assert!(
        !stored(&changed),
        "a program stored for the referent's old bytes is not served once its bytes move"
    );
    assert_ne!(
        cold.subject, changed.subject,
        "the re-resolve answers the changed referent, not the one the warm load carried"
    );

    // The file link itself is retargeted, to a second referent with other bytes. The link's fact
    // accounts for the spelled path and the referent's content fact for the bytes, and the address
    // moves with the bytes: this is the case the control's name promised and never had.
    let second_referent = outside.join(format!("{provider}-moved.dag"));
    std::fs::write(
        &second_referent,
        format!("module {provider}\n\nfn base() -> Int {{ 9 }}\n"),
    )
    .expect("the second referent's bytes");
    std::fs::remove_file(root_b.join("p.dag")).expect("the old file link leaves");
    std::os::unix::fs::symlink(&second_referent, root_b.join("p.dag"))
        .expect("the file link now points at the second referent");
    let fourth = EntrySession::per_entry(&all);
    let retargeted = load_with(&fourth, entry(), &functions, Some(package.store.as_path()))
        .expect("the entry resolves through the retargeted file link");
    assert!(
        !stored(&retargeted),
        "a program stored for the first referent is not served when the file link is retargeted"
    );
    assert_ne!(
        changed.subject, retargeted.subject,
        "the retargeted link answers the second referent"
    );

    // Back to the first referent's original bytes. A commit writes at its own address;
    // `bound_to_budget` sweeps oldest first only once the family passes `FAMILY_BUDGET_BYTES`, so
    // nothing is evicted within the budget and the manifest the unchanged tree was served from is
    // still there.
    std::fs::remove_file(root_b.join("p.dag")).expect("the second link leaves");
    std::os::unix::fs::symlink(&referent, root_b.join("p.dag"))
        .expect("the file link points at the first referent again");
    std::fs::write(&referent, &body).expect("the referent's bytes return");
    let fifth = EntrySession::per_entry(&all);
    let again = load_with(&fifth, entry(), &functions, Some(package.store.as_path()))
        .expect("the same unchanged tree replays warm once more");
    assert!(
        stored(&again),
        "the address is (scope, closure), so a tree that returns to bytes it was resolved at \
         replays warm from the manifest committed then; a commit evicts nothing within the budget, \
         so its neighbours stay"
    );

    // The root's own directory is renamed and the root becomes a link to it. The load is still
    // ACCEPTED: `source_root_identity` canonicalises, so the walked root's identity is that same
    // directory before and after and `recorded_candidate_under_walked_root` still admits the
    // candidate -- refusing here would refuse a lawful read. But the LOOKUP misses, for two
    // reasons at once, and either alone misses it. (1) The provider went through
    // `under_source_roots`, which records ("contain", spelled) observed at
    // `containment_observation` -- the canonicalised parent -- and `manifest_holds` observes every
    // fact again, so `.../B` becoming `.../B-moved` is a changed fact. (2) `program_scope` hashes
    // `canonical_under_workspace` of every selected root and the root's own spelling is `.../B`,
    // whose identity is `.../B-moved` once the directory has been renamed: the scope moves, so the
    // stored manifest is not even looked under, with or without the contain fact. Not stored -- an
    // unneeded miss, the safe side, and nothing is served that the tree no longer justifies. But it
    // is the SAME program: `LoadedProgram.subject` is `subject_digest_for_closure(
    // &resolved.sources)`, a digest of the resolved sources and not of the read set, and the
    // sources never moved. What moved belongs to the store's address and manifest, not to the
    // program.
    let moved = tree.path().join("B-moved");
    std::fs::rename(&root_b, &moved).expect("the directory leaves");
    std::os::unix::fs::symlink(&moved, &root_b).expect("the directory itself becomes a link");
    let sixth = EntrySession::per_entry(&all);
    let after_move = load_with(&sixth, entry(), &functions, Some(package.store.as_path()))
        .expect("the root still names the file: its identity is the directory the link leads to");
    assert!(
        !stored(&after_move),
        "the renamed root moves both the store's scope (program_scope hashes each selected root's \
         canonical identity) and the provider's contain fact (observed at the canonical parent), so \
         the lookup misses and the entry resolves afresh"
    );
    assert_eq!(
        again.subject, after_move.subject,
        "the moved root moves the store's address, not the program: the subject is \
         `subject_digest_for_closure` of the sources, and no source moved"
    );
}

#[test]
fn a_directory_link_replaced_in_the_path_a_file_link_walks_moves_the_store_s_answer() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_hopdir");
    let tree = TempTree::create("hopdir");
    let root_b = tree.path().join("B");
    let d = tree.path().join("D");
    let hop = d.join("hop");
    let elsewhere = tree.path().join("elsewhere");
    std::fs::create_dir_all(&root_b).expect("the root that names the file");
    std::fs::create_dir_all(&hop).expect("the ordinary directory the link text walks through");
    std::fs::create_dir_all(&elsewhere).expect("the directory the name becomes");
    let provider = cust_name("hopdir");
    std::fs::write(
        d.join(format!("{provider}.dag")),
        format!("module {provider}\n\nfn base() -> Int {{ 3 }}\n"),
    )
    .expect("the file the text reaches while the name is an ordinary directory");
    std::fs::write(
        tree.path().join(format!("{provider}.dag")),
        format!("module {provider}\n\nfn base() -> Int {{ 7 }}\n"),
    )
    .expect("the file the same text reaches once the name is a link");
    std::os::unix::fs::symlink(format!("../D/hop/../{provider}.dag"), root_b.join("p.dag"))
        .expect("the root names the file through a directory the text walks up out of");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {provider} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(root_b.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let entry = || ProgramEntry::Path(&entry_rel);
    let functions = ["a_holds".to_string()];

    let first = EntrySession::per_entry(&all);
    let cold = load_with(&first, entry(), &functions, Some(package.store.as_path()))
        .expect("the entry resolves: the root names the file and the text reaches a file");
    assert!(!stored(&cold), "the first load resolves");
    let second = EntrySession::per_entry(&all);
    let warm = load_with(&second, entry(), &functions, Some(package.store.as_path()))
        .expect("the store serves the unchanged tree");
    assert!(
        stored(&warm),
        "an unchanged tree publishes and replays warm through the link and the directory it walks"
    );
    assert_eq!(
        cold.subject, warm.subject,
        "cold and warm name one answer for one tree"
    );

    // The name the link text walks through stops being an ordinary directory and becomes a link.
    // The spelled link's own text is untouched, so an observation of the text alone records
    // nothing about this: the file the read reaches is the other one, with other bytes. The
    // resolved place is part of what the link fact observes, so the stored manifest no longer
    // holds and the store serves nothing it did not read this tree for.
    std::fs::remove_dir(&hop).expect("the ordinary directory leaves");
    std::os::unix::fs::symlink(&elsewhere, &hop).expect("the same name becomes a link");
    let third = EntrySession::per_entry(&all);
    let after = load_with(&third, entry(), &functions, Some(package.store.as_path()))
        .expect("the same spelling still reaches a file: only the walk through the name changed");
    assert!(
        !stored(&after),
        "the file a link reaches is a fact of the record, so a program stored for the bytes behind \
         the ordinary directory is not served once that directory becomes a link"
    );
    assert_ne!(
        warm.subject, after.subject,
        "the answer is the file the link text reaches now, not the one the warm load carried"
    );
}

#[test]
fn an_entry_directory_moved_out_of_its_root_and_replaced_by_a_link_refuses_warm_as_it_refuses_cold()
{
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_entrymove");
    let tree = TempTree::create("entrymove");
    let module = package.module.clone();
    package.write(
        "a.dag",
        format!("module {module}\n\ntest fn a_holds() -> Bool {{\n  true\n}}\n"),
    );
    let entry_rel = package.rel("a.dag");
    let entry = || ProgramEntry::Path(&entry_rel);
    let functions = ["a_holds".to_string()];

    let first = EntrySession::per_entry(&roots);
    let cold = load_with(&first, entry(), &functions, Some(package.store.as_path()))
        .expect("the entry resolves from inside its root");
    assert!(!stored(&cold), "the first load resolves");
    let second = EntrySession::per_entry(&roots);
    let warm = load_with(&second, entry(), &functions, Some(package.store.as_path()))
        .expect("the store serves the unchanged tree");
    assert!(
        stored(&warm),
        "an unchanged tree publishes the entry and replays it warm"
    );

    // The entry's own directory leaves every root and a link stands in its place, so the spelling
    // still opens the same bytes. The entry route decided, by the canonical directory, that no
    // root held it and recorded nothing: a warm load never reaches that decision, and the entry's
    // file fact is unchanged through the link, so the store serves what the cold route refuses.
    // The route records its answer, so warm refuses as cold does.
    let moved = tree.path().join("moved-entry");
    std::fs::rename(&package.dir, &moved).expect("the entry's directory leaves its root");
    std::os::unix::fs::symlink(&moved, &package.dir)
        .expect("a link stands where the directory was");

    let cold_store = tree.path().join("cold-store");
    std::fs::create_dir_all(&cold_store).expect("a store with nothing in it");
    let third = EntrySession::per_entry(&roots);
    let refused_cold = load_with(&third, entry(), &functions, Some(cold_store.as_path()));
    let cold_said = match refused_cold {
        Err(refusal) => format!("{refusal:?}"),
        Ok(loaded) => panic!(
            "the cold route served an entry whose directory no root holds, where the warm route \
             must refuse it too (stored: {})",
            stored(&loaded)
        ),
    };
    assert!(
        cold_said.contains("which no source root holds"),
        "the cold refusal names the entry's directory and the roots: {cold_said}"
    );

    let fourth = EntrySession::per_entry(&roots);
    match load_with(&fourth, entry(), &functions, Some(package.store.as_path())) {
        Err(refusal) => {
            let said = format!("{refusal:?}");
            assert!(
                said.contains("which no source root holds"),
                "the warm refusal is the cold refusal, not a different complaint: {said}"
            );
        }
        Ok(loaded) => panic!(
            "the store served an entry whose directory no root holds, because the entry route \
             decided by the canonical directory and recorded nothing: the same spelling is still \
             openable, so the entry's own facts all still hold (stored: {})",
            stored(&loaded)
        ),
    }
}

#[test]
fn a_relative_entry_from_a_nested_directory_is_checked_and_opened_as_the_same_file() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_nestedcwd");
    let module = package.module.clone();
    package.write(
        "a.dag",
        format!("module {module}\n\ntest fn a_holds() -> Bool {{\n  true\n}}\n"),
    );
    let entry_rel = package.rel("a.dag");
    let functions = ["a_holds".to_string()];

    let at_home = EntrySession::per_entry(&roots);
    let home = load_with(
        &at_home,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the workspace-relative spelling resolves from the workspace");
    assert!(!stored(&home), "the first load resolves and records");

    // The same spelling, from a directory inside the workspace -- in a CHILD process with its
    // own empty store. A second in-process load could come from the store the first one filled,
    // reading nothing, and `set_current_dir` is process-wide while other tests run as threads.
    // The leg answers cold, from its own cwd, and reports its subject for the comparison below.
    let tag = format!(
        "nested_{}_{}",
        std::process::id(),
        FIXTURE.fetch_add(1, Ordering::Relaxed)
    );
    let child_store = std::env::temp_dir().join(format!("gunbc-load-nested-{tag}"));
    std::fs::create_dir_all(&child_store).expect("a fresh store for the nested leg");
    let exe = std::env::current_exe().expect("this test binary, to spawn the nested leg in");
    let outcome = std::process::Command::new(exe)
        .arg("--exact")
        .arg("cli_run::load_route_tests::the_nested_entry_leg_resolves_cold_from_its_own_directory")
        .arg("--test-threads=1")
        .arg("--nocapture")
        .env(NESTED_ENTRY_LEG_MARKER, &tag)
        .env("GUNBC_LOAD_NESTED_STORE", &child_store)
        .env("GUNBC_LOAD_NESTED_ENTRY", &entry_rel)
        .output()
        .expect("the nested leg spawns");
    let stdout = String::from_utf8_lossy(&outcome.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&outcome.stderr).into_owned();
    assert!(
        outcome.status.success() && stdout.contains(&format!("NESTED_LEG_DONE {tag}")),
        "the nested leg failed or never reported: {stdout}\n{stderr}"
    );
    let expected = format!("NESTED_SUBJECT {:?}", home.subject);
    assert!(
        stdout.contains(&expected),
        "one file, one answer, whichever directory the command was handed it from: the cold \
         nested answer differs from the workspace answer. expected line {expected:?} in:\n{stdout}"
    );
    let _ = std::fs::remove_dir_all(&child_store);
}

const NESTED_ENTRY_LEG_MARKER: &str = "GUNBC_LOAD_ROUTE_NESTED_LEG";

/// The nested leg of `a_relative_entry_from_a_nested_directory_is_checked_and_opened_as_the_same_file`:
/// spawned as its own process, so the process-wide working directory is this leg's alone, and
/// with a store no earlier load touched, so the answer can only come from opening the entry.
#[test]
fn the_nested_entry_leg_resolves_cold_from_its_own_directory() {
    let tag = match std::env::var(NESTED_ENTRY_LEG_MARKER) {
        Ok(tag) => tag,
        Err(_) => {
            println!("NESTED_LEG_SKIPPED: this leg runs only when its control spawns it");
            return;
        }
    };
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let child_store = std::env::var("GUNBC_LOAD_NESTED_STORE").expect("the leg's own store");
    let entry_rel = std::env::var("GUNBC_LOAD_NESTED_ENTRY").expect("the entry spelling");
    let functions = ["a_holds".to_string()];
    let prior = std::env::current_dir().expect("the working directory before the nested one");
    std::env::set_current_dir(workspace_root().join("dag/test/claim"))
        .expect("enter a nested directory");
    let from_nested = load_with(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(Path::new(&child_store)),
    );
    std::env::set_current_dir(&prior).expect("leave the nested directory");
    let nested = from_nested.expect(
        "the same workspace-relative spelling resolves from a nested directory: the entry is \
         checked, opened and recorded under one anchored path",
    );
    assert!(
        !stored(&nested),
        "the leg speaks with a store nothing has filled, so a stored answer here is the parent's \
         answer leaking in (stored={})",
        stored(&nested)
    );
    println!("NESTED_SUBJECT {:?}", nested.subject);
    println!("NESTED_LEG_DONE {tag}");
}

struct OrderCorpus {
    _tree: TempTree,
    corpus: PathBuf,
    alias: PathBuf,
    module: String,
}

impl OrderCorpus {
    fn create() -> Self {
        let tree = TempTree::create("orders");
        let dir = tree.path().to_path_buf();
        let corpus = dir.join("corpus");
        std::fs::create_dir_all(&corpus).expect("the corpus");
        let module = cust_name("orders");
        std::fs::write(
            corpus.join(format!("{module}.dag")),
            format!("module {module}\n\nfn base() -> Int {{ 3 }}\n"),
        )
        .expect("the corpus' module");
        let alias = dir.join("alias");
        std::os::unix::fs::symlink(&corpus, &alias).expect("the alias stands for the corpus");
        Self {
            _tree: tree,
            corpus,
            alias,
            module,
        }
    }

    fn roots(&self, order: &[&str]) -> Vec<String> {
        let mut all = enter_workspace();
        for name in order {
            let path = match *name {
                "corpus" => &self.corpus,
                "alias" => &self.alias,
                other => panic!("unknown root cell {other}"),
            };
            all.push(path.to_string_lossy().into_owned());
        }
        all
    }
}

#[test]
fn each_order_of_the_same_roots_is_its_own_store_scope_and_is_never_served_the_other_answer() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let corpus = OrderCorpus::create();
    let package = Package::create("zz_load_orders");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {provider} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module,
            provider = corpus.module
        ),
    );
    let entry = package.rel("a.dag");
    let functions = vec!["a_holds".to_string()];
    let store = package.store.as_path();

    let load = |order: &[&str]| {
        let roots = corpus.roots(order);
        let session = EntrySession::per_entry(&roots);
        load_with(
            &session,
            ProgramEntry::Path(&entry),
            &functions,
            Some(store),
        )
        .unwrap_or_else(|refusal| panic!("{order:?} must load: {refusal}"))
    };

    let cold = load(&["corpus", "alias"]);
    assert!(!stored(&cold), "the first walk of [corpus, alias] resolves");
    assert!(
        cold.source_indices
            .keys()
            .any(|k| k.ends_with(&format!("corpus/{}.dag", corpus.module))),
        "the first-walked root's located spelling keys the answer, got {:?}",
        cold.source_indices.keys().collect::<Vec<_>>()
    );
    let repeat = load(&["corpus", "alias"]);
    assert!(
        stored(&repeat),
        "the same argv in the same order must reach the stored program"
    );

    let flipped = load(&["alias", "corpus"]);
    assert!(
        !stored(&flipped),
        "[alias, corpus] must not be served the graph the [corpus, alias] walk built: the answer \
         carries the first-walked root's spelling"
    );
    assert!(
        flipped
            .source_indices
            .keys()
            .any(|k| k.ends_with(&format!("alias/{}.dag", corpus.module))),
        "the flipped order answers with the alias spelling it walked first, got {:?}",
        flipped.source_indices.keys().collect::<Vec<_>>()
    );
    assert_eq!(
        cold.subject, flipped.subject,
        "both orders resolve the same program; only the walk's answer differs"
    );
    let flipped_repeat = load(&["alias", "corpus"]);
    assert!(
        stored(&flipped_repeat),
        "the flipped order hits its own stored program on its own repeat"
    );

    let one = load(&["corpus"]);
    assert!(
        !stored(&one),
        "one root named alone is another argv and another key"
    );
    let one_repeat = load(&["corpus"]);
    assert!(stored(&one_repeat), "the single root hits its own key");
    let one_by_alias = load(&["alias"]);
    assert!(
        !stored(&one_by_alias),
        "the same directory spoken through the alias is a second key, never a shared hit"
    );
    assert!(
        one_by_alias
            .source_indices
            .keys()
            .any(|k| k.ends_with(&format!("alias/{}.dag", corpus.module))),
        "the alias-named run answers through the alias spelling"
    );
    let one_by_alias_repeat = load(&["alias"]);
    assert!(
        stored(&one_by_alias_repeat),
        "the alias-named run hits its own key on its own repeat"
    );
}

// ── the four gaps the side chat found at this head: each control is run before the repair that
// closes it, so each falls first. Cold and warm both go through the store. ──────────────────────

/// Was the containment comparison recorded, whatever it answered? The path a candidate was spelled
/// by ends in the same file name it was reached under, so the suffix names the candidate.
fn contain_fact_recorded(reads: &super::demand_acquire::AcquiredReads, suffix: &str) -> bool {
    reads
        .facts
        .iter()
        .any(|(kind, path)| kind == "contain" && path.ends_with(suffix))
}

fn store_program_records(store: &Path) -> usize {
    let programs = store.join("v2").join("programs");
    match std::fs::read_dir(&programs) {
        Ok(entries) => entries
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().is_some_and(|x| x == "rp"))
            .count(),
        Err(_) => 0,
    }
}

/// The census skipped a candidate whose canonical directory lies outside the walked root. The skip
/// is a decision, so it must leave the fact that carried it: change where the link behind that
/// candidate points and the warm load may no longer be served.
#[test]
fn the_census_records_the_comparison_that_skipped_a_candidate_outside_the_walked_root() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_censusskip");
    let tree = TempTree::create("censusskip");
    let r = tree.path().join("R");
    let out = tree.path().join("out");
    let z = r.join("z");
    std::fs::create_dir_all(r.join("a"))
        .expect("the root's own directory leaves room for the link");
    std::fs::create_dir_all(out.join("sub")).expect("the directory outside the root");
    std::fs::create_dir_all(&z).expect("the directory inside the root");
    let claimed = cust_name("censusskip");
    let body = format!("module {claimed}\n\nfn base() -> Int {{ 3 }}\n");
    std::fs::write(out.join("sub").join("x.dag"), &body)
        .expect("the outside candidate declares it");
    std::fs::write(z.join("x.dag"), &body).expect("the inside candidate declares it");
    let a = r.join("a");
    let _ = std::fs::remove_dir(&a);
    std::os::unix::fs::symlink(&out, &a).expect("R/a is a link out of the root");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {claimed} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(r.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let functions = ["a_holds".to_string()];
    let first = EntrySession::per_entry(&all);
    let cold = load_with(
        &first,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the census admits the file inside the root and skips the one the link carries out");
    assert!(!stored(&cold), "the first load resolves");
    let second = EntrySession::per_entry(&all);
    let warm = load_with(
        &second,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the unchanged tree replays warm");
    assert!(stored(&warm), "an unchanged tree is served from the store");

    std::fs::remove_dir_all(out.join("sub")).expect("the outside directory leaves the way");
    std::os::unix::fs::symlink(&z, out.join("sub"))
        .expect("out/sub is a link into the walked root");
    let third = EntrySession::per_entry(&all);
    let warm_after = load_with(
        &third,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the swapped tree still resolves");
    assert!(
        !stored(&warm_after),
        "CENSUS_SKIP_UNRECORDED: the store served the tree whose skipped candidate now lies \
         inside the walked root; the census made that comparison and recorded nothing"
    );
    // The proof beside the behaviour: the census compared the candidate's canonical directory with
    // the walked root, and the comparison stands in the read set whatever it answered.
    let swapped_store = tree.path().join("swapped-store");
    std::fs::create_dir_all(&swapped_store).expect("a store with nothing in it");
    let fourth = EntrySession::per_entry(&all);
    // The frame is this call's own: the global collector is another consumer's and can be taken
    // between begin and take.
    let (swapped, after_swap) = with_read_facts(|| {
        load_with(
            &fourth,
            ProgramEntry::Path(&entry_rel),
            &functions,
            Some(swapped_store.as_path()),
        )
    });
    let _ = swapped.expect("the swapped tree resolves on a cold store too");
    assert!(
        contain_fact_recorded(&after_swap, "R/a/sub/x.dag"),
        "CENSUS_SKIP_UNRECORDED: the candidate the census skipped at R/a/sub/x.dag carries no \
         contain fact, so nothing in the read set says where its directory really lay"
    );
}

/// The second form: the link behind the skipped candidate points at a DIFFERENT duplicate under a
/// pruned directory. The cold route refuses the duplicate; the warm route must not succeed.
#[test]
fn a_candidate_reached_by_a_link_to_a_pruned_duplicate_refuses_warm_as_it_refuses_cold() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_prunedup");
    let tree = TempTree::create("prunedup");
    let r = tree.path().join("R");
    let out = tree.path().join("out");
    let z = r.join("z");
    let pruned = r.join("target");
    std::fs::create_dir_all(&r).expect("the custom root");
    std::fs::write(r.join("Cargo.toml"), "[package]\nname = \"prunedup\"\n")
        .expect("a cargo root, so the walker prunes target");
    std::fs::create_dir_all(out.join("sub")).expect("the directory outside the root");
    std::fs::create_dir_all(&z).expect("the directory inside the root");
    std::fs::create_dir_all(&pruned).expect("the pruned directory inside the root");
    let claimed = cust_name("prunedup");
    std::fs::write(
        z.join("x.dag"),
        format!("module {claimed}\n\nfn base() -> Int {{ 3 }}\n"),
    )
    .expect("the admitted candidate declares it");
    std::fs::write(
        pruned.join("x.dag"),
        format!("module {claimed}\n\nfn base() -> Int {{ 4 }}\n"),
    )
    .expect("the pruned duplicate declares the same name with other bytes");
    let a = r.join("a");
    std::os::unix::fs::symlink(&out, &a).expect("R/a is a link out of the root");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {claimed} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(r.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let functions = ["a_holds".to_string()];
    let first = EntrySession::per_entry(&all);
    let cold = load_with(
        &first,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the pruned duplicate is not walked, so the load resolves");
    assert!(!stored(&cold), "the first load resolves");
    let second = EntrySession::per_entry(&all);
    let warm = load_with(
        &second,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    )
    .expect("the unchanged tree replays warm");
    assert!(stored(&warm), "an unchanged tree is served from the store");

    std::fs::remove_dir_all(out.join("sub")).expect("the outside directory leaves the way");
    std::os::unix::fs::symlink(&pruned, out.join("sub"))
        .expect("out/sub is a link to the pruned duplicate");
    let cold_store = tree.path().join("cold-store");
    std::fs::create_dir_all(&cold_store).expect("a store with nothing in it");
    let third = EntrySession::per_entry(&all);
    let cold_after = load_with(
        &third,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(cold_store.as_path()),
    );
    let cold_says = format!(
        "{}",
        cold_after
            .as_ref()
            .err()
            .map(|r| r.to_string())
            .unwrap_or_default()
    );
    assert!(
        cold_after.is_err(),
        "the cold route must refuse the duplicate the link now carries inside the root \
         (it answered Ok); the swap left no trace: {cold_says}"
    );
    let fourth = EntrySession::per_entry(&all);
    match load_with(
        &fourth,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    ) {
        Ok(loaded) => panic!(
            "PRUNED_DUPLICATE_SERVED_WARM: the warm route served a tree the cold route refuses; \
             stored={} and the cold refusal was {cold_says}",
            stored(&loaded)
        ),
        Err(_) => {}
    }
    // The proof beside the behaviour. Both routes refuse the duplicate, so the only thing that can
    // tell the two trees apart is the fact the census left when it skipped the candidate.
    let swapped_store = tree.path().join("swapped-store");
    std::fs::create_dir_all(&swapped_store).expect("a store with nothing in it");
    let fifth = EntrySession::per_entry(&all);
    let (_refused, after_swap) = with_read_facts(|| {
        load_with(
            &fifth,
            ProgramEntry::Path(&entry_rel),
            &functions,
            Some(swapped_store.as_path()),
        )
    });
    assert!(
        contain_fact_recorded(&after_swap, "R/a/sub/x.dag"),
        "PRUNED_DUPLICATE_UNRECORDED: the candidate the census skipped at R/a/sub/x.dag, which the \
         link now carries to the pruned duplicate, left no contain fact behind; the refusal the \
         cold route gave rests on a comparison the read set cannot see"
    );
}

/// The store must not let the referent of a link be accounted for by another file's bytes just
/// because `module_index_path_key` folds a backslash in its name into a directory separator.
#[test]
fn a_link_whose_referent_name_carries_a_backslash_accounts_for_no_other_file_s_bytes() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let _roots = enter_workspace();
    let tree = TempTree::create("backslash");
    let pkg = tree.path().join("pkg");
    std::fs::create_dir_all(pkg.join("we")).expect("the directory the folded key leads to");
    let bytes = "module probe.backslash\n\nfn carried() -> Int { 7 }\n";
    let backslash = pkg.join("we\\ird.dag");
    std::fs::write(&backslash, bytes).expect("the file whose name carries a backslash");
    std::fs::write(pkg.join("we").join("ird.dag"), bytes).expect("the other file, same bytes");
    let link = pkg.join("lin.dag");
    std::os::unix::fs::symlink(&backslash, &link)
        .expect("the link carries the backslash file's bytes");

    // Record through the REAL recorder, as a production link read does: ONE call at the link's
    // original path beside the key. A production link read has no second call for the referent;
    // the chain of this one walks the link and records the referent itself, and the referent's
    // name is one the key folds.
    let link_key = super::module_index_path_key(&link);
    let referent_key = super::module_index_path_key(&backslash);
    assert_eq!(
        referent_key,
        super::module_index_path_key(&pkg.join("we").join("ird.dag")),
        "the fixture is the reviewer's case: the referent's key names the other file"
    );
    let ((), reads) = super::demand_acquire::with_read_facts(|| {
        super::demand_acquire::read_set_record_consumed(&link, &link_key, bytes);
    });
    let reason = reads
        .unpublishable
        .clone()
        .expect("the recorder marks the read set whose referent name the key folds");
    assert!(
        reason.contains("we\\ird.dag"),
        "the reason is the first odd path's own spelling: {reason}"
    );
    match super::resolved_program_store::observe_read_set(
        &workspace_root(),
        &reads,
        &im::HashMap::new(),
    ) {
        Ok(facts) => panic!(
            "LINK_BACKSLASH_PUBLISHED: {} facts published, although the link's referent is not the \
             file its folded key names; another file's bytes accounted for this read",
            facts.len()
        ),
        Err(cause) => assert!(
            cause.contains("we\\ird.dag"),
            "the publish gate refuses the marked set and names the odd path: {cause}"
        ),
    }
}

#[test]
fn an_observation_carrying_a_line_break_refuses_publication() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_linebreak");
    let tree = TempTree::create("linebreak");
    let r = tree.path().join("R");
    let odd = r.join("odd\nname");
    std::fs::create_dir_all(&odd).expect("the directory whose name carries a line break");
    let claimed = cust_name("linebreak");
    std::fs::write(
        odd.join("x.dag"),
        format!("module {claimed}\n\nfn base() -> Int {{ 3 }}\n"),
    )
    .expect("the file behind the link declares it");
    // The fact's own path must carry no line break, or the path's guard catches it first: the
    // candidate is spelled through a link, and only where the link leads does the name appear.
    std::os::unix::fs::symlink(&odd, r.join("sub"))
        .expect("R/sub is a link to the directory named across a line break");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {claimed} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(r.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let functions = ["a_holds".to_string()];
    let first = EntrySession::per_entry(&all);
    let first_load = load_with(
        &first,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    );
    assert!(
        first_load.is_ok(),
        "LINE_BREAK_FIRST_LOAD: the entry importing through a directory link to a name carrying a \
         line break must still be ANSWERED cold; only the store is refused: {:?}",
        first_load.as_ref().err()
    );
    let records = store_program_records(package.store.as_path());
    assert_eq!(
        records, 0,
        "LINE_BREAK_PUBLISHED: {records} program(s) published although the containment observation \
         of R/sub/x.dag names a directory across a line break, which no manifest line can hold"
    );
    let second = EntrySession::per_entry(&all);
    match load_with(
        &second,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    ) {
        Ok(loaded) => assert!(
            !stored(&loaded),
            "LINE_BREAK_SERVED: the load was served from a store that cannot hold the observation \
             its entry needs (stored={})",
            stored(&loaded)
        ),
        Err(cause) => {
            let said = cause.to_string();
            assert!(
                !said.to_lowercase().contains("corrupt"),
                "the load refused as corrupt, which is a manifest an unreadable observation got \
                 into: {said}"
            );
        }
    }
    let third = EntrySession::per_entry(&all);
    let (_answered, reads) = with_read_facts(|| {
        load_with(
            &third,
            ProgramEntry::Path(&entry_rel),
            &functions,
            Some(package.store.as_path()),
        )
    });
    assert!(
        contain_fact_recorded(&reads, "R/sub/x.dag"),
        "LINE_BREAK_UNRECORDED: the containment of R/sub/x.dag was compared and not recorded, so \
         the refusal below has nothing beside it: {reads:?}"
    );
}

/// A link whose target is gone is not an absent path: the cold route refuses where an absent path
/// is skipped, and both routes must say so about the same path.
#[test]
fn a_dangling_link_under_a_walked_root_refuses_on_both_routes_and_names_its_path() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_dangling");
    let tree = TempTree::create("dangling");
    let r = tree.path().join("R");
    std::fs::create_dir_all(&r).expect("the custom root");
    let claimed = cust_name("dangling");
    std::fs::write(
        r.join("good.dag"),
        format!("module {claimed}\n\nfn base() -> Int {{ 3 }}\n"),
    )
    .expect("the file the census admits");
    let gone = tree.path().join("gone.dag");
    std::os::unix::fs::symlink(&gone, r.join("dangling.dag"))
        .expect("a link to a target that is not there");
    package.write(
        "a.dag",
        format!(
            "module {m}.a\nimport {claimed} {{ base }}\n\ntest fn a_holds() -> Bool {{\n  base() > 0\n}}\n",
            m = package.module
        ),
    );
    let mut all = roots.clone();
    all.push(r.to_string_lossy().into_owned());
    let entry_rel = package.rel("a.dag");
    let functions = ["a_holds".to_string()];
    let first = EntrySession::per_entry(&all);
    let cold = load_with(
        &first,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    );
    let cold_says = format!(
        "{}",
        cold.as_ref()
            .err()
            .map(|r| r.to_string())
            .unwrap_or_default()
    );
    assert!(
        cold_says.contains("dangling.dag"),
        "the cold route refused, but not about the dangling link: {cold_says}"
    );
    let second = EntrySession::per_entry(&all);
    match load_with(
        &second,
        ProgramEntry::Path(&entry_rel),
        &functions,
        Some(package.store.as_path()),
    ) {
        Ok(loaded) => panic!(
            "DANGLING_LINK_SERVED_WARM: the warm route served a tree the cold route refused, \
             stored={}",
            stored(&loaded)
        ),
        Err(cause) => {
            let warm_says = cause.to_string();
            assert!(
                warm_says.contains("dangling.dag"),
                "the warm route refused for another reason than the cold route: {warm_says} \
                 against {cold_says}"
            );
        }
    }
    assert_eq!(
        store_program_records(package.store.as_path()),
        0,
        "a tree the cold route refuses published a program anyway"
    );
}

/// The route of `gunbc test`: the selection hands `ProgramEntry::Read` a source whose `path`
/// is a key, folded -- so the entry must carry the path the open used. The selection walks a
/// root that holds both spellings, while the loading session knows only a clean root: the
/// Read arm is the only route by which the odd name reaches the recorder, and a fallback to
/// the source's key would erase it there. The odd entry publishes nothing under the other
/// file's name, and the store never answers for the real file with the odd file's program.
#[test]
fn a_claim_entry_whose_own_name_the_key_folds_is_refused_by_the_census() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let _roots = enter_workspace();
    let tree = TempTree::create("foldentryread");
    let claim_rel = tree
        .path()
        .strip_prefix(workspace_root())
        .expect("the claim root is inside the workspace")
        .to_string_lossy()
        .into_owned();
    let claim = tree.path().join("claim");
    std::fs::create_dir_all(&claim).expect("the claim root");
    let odd = claim.join("we\\ird.dag");
    std::fs::write(
        &odd,
        "module probe.fold_entry_read\n\nfn carried() -> Int { 7 }\n",
    )
    .expect("the claim file whose own name the key folds");
    // The file the folded key names stands beside it, so a publish under the folded key has a
    // real file to observe -- this is the mix-up the rule must refuse.
    std::fs::create_dir_all(claim.join("we")).expect("the folder the folded key names");
    std::fs::write(
        claim.join("we/ird.dag"),
        "module probe.fold_entry_twin\n\nfn carried() -> Int { 9 }\n",
    )
    .expect("the file the folded key names");
    // The loading session's own root holds neither file, so its census reads nothing that could
    // mark the set: only the path the Read arm carries can bring the odd name.
    let clean_rel = tree
        .path()
        .join("clean")
        .strip_prefix(workspace_root())
        .expect("the clean root is inside the workspace")
        .to_string_lossy()
        .into_owned();
    std::fs::create_dir_all(tree.path().join("clean")).expect("the clean root");
    std::fs::write(
        tree.path().join("clean").join("harmless.dag"),
        "module probe.harmless\n\nfn kept() -> Int { 1 }\n",
    )
    .expect("a clean file in the clean root");
    let store = tree.path().join("store");
    std::fs::create_dir_all(&store).expect("store directory");
    // REFUSED WHERE IT ENTERS: the claim census walks the claim root, and a file whose own name
    // the key cannot hold never leaves that walk -- the selection itself refuses, by name, so no
    // folded key can ever be handed to the load route.
    let said = match super::demand_acquire::DemandAcquisition::for_claims(&[claim_rel.clone()]) {
        Ok(acquisition) => {
            match acquisition.select(&[], &|candidate: &str| candidate == "probe.fold_entry_read") {
                Ok(selected) => panic!(
                "FOLD_ENTRY_READ_ADMITTED: the claim census selected a file whose name the key \
                 folds: {} entry(ies)",
                selected.len()
            ),
                Err(cause) => cause,
            }
        }
        Err(cause) => cause,
    };
    assert!(
        said.contains("we\\ird.dag") && said.contains("refuses"),
        "the claim census admitted the folded name instead of refusing it by name: {said}"
    );
    // The clean twin beside it answers its own loads: cold, published, then warm. The odd name
    // never reaches a key, so the twin's program lives where only the twin's loads look it up.
    let twin_key = format!("{claim_rel}/we/ird.dag");
    let twin_source = std::rc::Rc::new(crate::v1_compiler_compile::SourceFile {
        path: twin_key.clone(),
        content: std::fs::read_to_string(claim.join("we/ird.dag")).expect("the clean twin"),
    });
    let twin_functions = vec!["probe.fold_entry_twin.carried".to_string()];
    let first = load_program(
        &EntrySession::per_entry(&[clean_rel.clone()]),
        ProgramEntry::Read {
            module: "probe.fold_entry_twin",
            source: &twin_source,
        },
        &twin_functions,
        Some(store.as_path()),
        &workspace_root(),
    )
    .expect("the clean twin resolves");
    assert!(
        !stored(&first) && store_program_records(store.as_path()) > 0,
        "the clean twin's own load published nothing (stored={}, records={})",
        stored(&first),
        store_program_records(store.as_path())
    );
    let twin_again = std::rc::Rc::new(crate::v1_compiler_compile::SourceFile {
        path: twin_key.clone(),
        content: twin_source.content.clone(),
    });
    let third = load_program(
        &EntrySession::per_entry(&[clean_rel.clone()]),
        ProgramEntry::Read {
            module: "probe.fold_entry_twin",
            source: &twin_again,
        },
        &twin_functions,
        Some(store.as_path()),
        &workspace_root(),
    )
    .expect("the clean twin resolves again");
    assert!(
        stored(&third) && third.subject == first.subject,
        "FOLD_ENTRY_READ_PUBLISHED: the store answers nothing, or not the twin's own program, \
         for the real file (stored={}, same_subject={})",
        stored(&third),
        third.subject == first.subject
    );
}

/// The entry refuses its own name BEFORE the store lookup, on the Read arm too: a selection
/// that could ever hand a folded key back gets a typed refusal, not a warm answer.
#[test]
fn an_entry_read_whose_own_name_the_key_folds_is_refused_before_the_store() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let _roots = enter_workspace();
    let package = Package::create("zz_load_readrefuse");
    let source = std::rc::Rc::new(crate::v1_compiler_compile::SourceFile {
        path: format!(
            "target/zz_load_readrefuse_{}/we\\ird.dag",
            std::process::id()
        ),
        content: "module probe.readrefuse\n\nfn carried() -> Int { 7 }\n".to_string(),
    });
    match load_program(
        &EntrySession::per_entry(&[]),
        ProgramEntry::Read {
            module: "probe.readrefuse",
            source: &source,
        },
        &["probe.readrefuse.carried".to_string()],
        Some(package.store.as_path()),
        &workspace_root(),
    ) {
        Ok(loaded) => panic!(
            "READ_ENTRY_ADMITTED: a source whose path the key cannot hold loaded (stored={})",
            stored(&loaded)
        ),
        Err(refusal) => {
            let said = refusal.to_string();
            assert!(
                said.contains("the entry cannot be loaded") && said.contains("we\\ird.dag"),
                "the Read arm admitted the unholdable name without naming it: {said}"
            );
        }
    }
    assert_eq!(
        store_program_records(package.store.as_path()),
        0,
        "a refused entry stores nothing"
    );
}

/// The ORDER of the reviewer's warm bypass: the clean twin is loaded first and its program is
/// warm in the store; the odd spelling of the same file is then supplied. It is refused by name
/// before the store, so the twin's warm program can never answer for it.
#[test]
fn an_odd_spelling_is_refused_after_its_clean_twin_is_warm() {
    let _held = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let package = Package::create("zz_load_warmorder");
    let entry_body = format!(
        "module {m}\n\ntest fn a_holds() -> Bool {{\n  true\n}}\n",
        m = package.module
    );
    std::fs::create_dir_all(package.dir.join("pkg")).expect("the package directory");
    std::fs::write(package.dir.join("pkg").join("b.dag"), &entry_body).expect("the clean twin");
    std::fs::write(package.dir.join("pkg").join("b\\c.dag"), &entry_body)
        .expect("the odd spelling, same bytes");
    let clean_rel = package
        .dir
        .join("pkg")
        .join("b.dag")
        .strip_prefix(workspace_root())
        .expect("under the workspace")
        .to_string_lossy()
        .into_owned();
    let odd_rel = package
        .dir
        .join("pkg")
        .join("b\\c.dag")
        .strip_prefix(workspace_root())
        .expect("under the workspace")
        .to_string_lossy()
        .into_owned();
    let functions = ["a_holds".to_string()];
    let load = |spelling: &str| {
        load_program(
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(spelling),
            &functions,
            Some(package.store.as_path()),
            &workspace_root(),
        )
    };
    let first = load(&clean_rel).expect("the clean twin loads");
    assert!(
        !stored(&first) && store_program_records(package.store.as_path()) > 0,
        "the clean twin published its own program (stored={}, records={})",
        stored(&first),
        store_program_records(package.store.as_path())
    );
    let warm = load(&clean_rel).expect("the clean twin loads again");
    assert!(stored(&warm), "the clean twin is warm");
    let records_before = store_program_records(package.store.as_path());
    match load(&odd_rel) {
        Ok(loaded) => panic!(
            "WARM_ORDER_SERVED: the odd spelling was answered -- warm or otherwise -- although \\
             its name cannot key a file (stored={})",
            stored(&loaded)
        ),
        Err(refusal) => {
            let said = refusal.to_string();
            assert!(
                said.contains("the entry cannot be loaded") && said.contains("b\\c.dag"),
                "the odd spelling refused without naming itself: {said}"
            );
        }
    }
    assert_eq!(
        store_program_records(package.store.as_path()),
        records_before,
        "the refused odd spelling touched the store the twin's program lives in"
    );
    assert!(
        stored(&load(&clean_rel).expect("the twin still answers")),
        "the twin's warm answer survives the refused sibling"
    );
}

/// A source root whose name carries the fold character is refused at its admission, by name.
#[test]
fn the_source_root_admission_refuses_a_root_name_the_key_cannot_hold() {
    match super::admit_source_root("target/we\\ird") {
        Ok(anchored) => panic!("SOURCE_ROOT_ADMITTED: {anchored}"),
        Err(cause) => assert!(
            cause.contains("the source-root admission refuses") && cause.contains("we\\ird"),
            "the refusal is not the admission's own words: {cause}"
        ),
    }
}

/// A claim root whose name carries the fold character is refused at its admission: the
/// `\\`-into-`/` rewrite that stood there folded one root's file into another root's key.
#[test]
fn the_claim_root_admission_refuses_a_root_name_the_key_cannot_hold() {
    match super::claim_route_admitted_roots(&["dag/we\\ird".to_string()]) {
        Ok(admitted) => panic!("CLAIM_ROOT_ADMITTED: {admitted:?}"),
        Err(cause) => assert!(
            cause.contains("Unholdable") && cause.contains("we\\ird"),
            "the claim admission did not refuse the folded root by name: {cause}"
        ),
    }
}
