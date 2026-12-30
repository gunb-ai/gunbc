use super::demand_acquire::{
    read_set_collect_begin, read_set_collect_take, with_read_facts, CustomRootDuplicate,
    DemandAcquisition,
};
use super::{
    load_program, run_claims, witness_layer_roots, workspace_root, ClaimMemberOutcome,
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
        crate::v1_interpreter::ExecutionMode::Hermetic,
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
        crate::v1_interpreter::ExecutionMode::Hermetic,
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
        let mut members = run_claims(
            &DemandAcquisition::for_claims(&roots).expect("admit the fixture roots"),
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
        crate::v1_interpreter::ExecutionMode::Hermetic,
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
            crate::v1_interpreter::ExecutionMode::Hermetic,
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

#[test]
fn preparation_is_consumed_across_entry_misses_and_invalidated_by_its_inputs() {
    use super::resolved_program_store::take_preparation_reads;
    let _guard = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let p = Package::create("zz_preparation");
    p.shared(7);
    for entry in ["a", "b", "c"] {
        p.consumer(entry);
    }
    // A new acquisition per load excludes the frontend's in-process memo.
    let load = |stem: &str| {
        take_preparation_reads();
        let loaded = load_in(&EntrySession::per_entry(&roots), &p, stem, Some(&p.store));
        (loaded, take_preparation_reads())
    };
    let (a, first) = load("a");
    let (b, second) = load("b");
    assert!(!stored(&a) && !stored(&b));
    let shared: Vec<_> = first
        .iter()
        .filter(|(key, _, _)| second.iter().any(|(k, _, hit)| *hit && key == k))
        .collect();
    for kind in ["tokenize", "declaration-reads"] {
        assert!(
            shared
                .iter()
                .any(|(_, operation, hit)| !*hit && operation == kind),
            "no common {kind} production"
        );
    }
    let fresh = load_in(&EntrySession::per_entry(&roots), &p, "b", None);
    assert_eq!(b.graph, fresh.graph);
    assert_eq!(b.subject, fresh.subject);
    let (warm, reads) = load("b");
    assert!(stored(&warm) && reads.is_empty());
    p.write(
        "unrelated.dag",
        format!("module {}.unrelated\nfn x() -> Int {{ 0 }}\n", p.module),
    );
    assert!(stored(&load("b").0));
    p.write(
        "a.dag",
        std::fs::read_to_string(p.dir.join("a.dag"))
            .unwrap()
            .replace("> 0", "> 3"),
    );
    let (leaf, reads) = load("a");
    assert!(!stored(&leaf));
    assert_ne!(a.subject, leaf.subject);
    assert!(shared
        .iter()
        .all(|(k, _, _)| reads.iter().any(|(key, _, hit)| *hit && key == k)));
    p.shared(8);
    let (edited, reads) = load("a");
    assert!(!stored(&edited));
    assert!(shared
        .iter()
        .all(|(k, _, _)| !reads.iter().any(|(key, _, _)| key == k)));
    let (edited_b, reads_b) = load("b");
    assert!(!stored(&edited_b));
    let (key, _, _) = reads
        .iter()
        .find(|(k, op, hit)| {
            !*hit
                && op == "declaration-reads"
                && reads_b.iter().any(|(other, _, used)| *used && other == k)
        })
        .expect("edited product shared again");
    let path = super::resolved_program_store::program_path(&p.store, key).with_extension("prep");
    std::fs::write(&path, b"damaged").unwrap();
    let err = load_program(
        crate::v1_interpreter::ExecutionMode::Hermetic,
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&p.rel("c.dag")),
        &["c_holds".to_string()],
        Some(&p.store),
        &workspace_root(),
    )
    .err()
    .expect("a third consumer must read the damaged product");
    assert!(err.to_string().contains("corrupt preparation"), "{err}");
    assert_eq!(std::fs::read(&path).unwrap(), b"damaged");
    let clean = load_in(&EntrySession::per_entry(&roots), &p, "a", None);
    assert_eq!(edited.graph, clean.graph);
    assert_eq!(edited.subject, clean.subject);
}

#[test]
fn preparation_rechecks_module_prefixes_and_selected_declarations() {
    use super::provider_acquire::BatchFrontend;
    use super::resolved_program_store::take_preparation_reads;
    let _guard = COLLECTOR.lock().unwrap_or_else(|e| e.into_inner());
    let roots = enter_workspace();
    let source = Rc::new(SourceFile {
        path: "demo.dag".into(),
        content: "module demo\nfn value() -> Int { other.provider.value() }\n".into(),
    });
    let parsed = BatchFrontend::default().parse(&source);
    let empty = Default::default();
    let present = ["other.provider".to_string()].into_iter().collect();
    let absent = parsed.declaration_product("demo", &empty).unwrap();
    assert!(absent.holds(&empty));
    assert!(!absent.holds(&present));
    let found = parsed.declaration_product("demo", &present).unwrap();
    assert!(found.holds(&present));
    assert!(!found.holds(&empty));

    let p = Package::create("zz_selected");
    p.shared(42);
    p.write(
        "choice.dag",
        format!(
            "module {m}.choice\nimport {m}.shared {{ base }}\nfn left() -> Int {{ 1 }}\nfn right() -> Int {{ base() }}\n",
            m = p.module
        ),
    );
    let select = |name: &str, store| {
        take_preparation_reads();
        let loaded = load_program(
            crate::v1_interpreter::ExecutionMode::Hermetic,
            &EntrySession::per_entry(&roots),
            ProgramEntry::Path(&p.rel("choice.dag")),
            &[name.to_string()],
            store,
            &workspace_root(),
        )
        .unwrap_or_else(|e| panic!("{e}"));
        (loaded, take_preparation_reads())
    };
    let (left, _) = select("left", Some(&p.store));
    let (right, reads) = select("right", Some(&p.store));
    assert!(!stored(&left) && !stored(&right));
    assert!(reads.iter().any(|(_, op, hit)| *hit && op == "tokenize"));
    assert!(reads
        .iter()
        .any(|(_, op, hit)| !*hit && op == "declaration-reads"));
    let (clean, _) = select("right", None);
    assert_eq!(right.graph, clean.graph);
    assert_eq!(right.subject, clean.subject);
}
