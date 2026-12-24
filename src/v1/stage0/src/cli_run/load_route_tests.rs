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
    // directory before and after and `census_candidate_under_walked_root` still admits the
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
    let home = load_with(&at_home, ProgramEntry::Path(&entry_rel), &functions, None)
        .expect("the workspace-relative spelling resolves from the workspace");

    // The same spelling, from a directory inside the workspace. The route that decides where the
    // entry lies anchors it at the workspace; the open has to be that same anchored path, or the
    // decision and the bytes come from two different files.
    let prior = std::env::current_dir().expect("the working directory before the nested one");
    std::env::set_current_dir(workspace_root().join("dag/test/claim"))
        .expect("enter a nested directory");
    let from_nested = load_with(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&entry_rel),
        &functions,
        None,
    );
    std::env::set_current_dir(&prior).expect("leave the nested directory");
    let nested = from_nested.expect(
        "the same workspace-relative spelling resolves from a nested directory: the entry is \
         checked, opened and recorded under one anchored path",
    );
    assert_eq!(
        home.subject, nested.subject,
        "one file, one answer, whichever directory the command was handed it from"
    );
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
