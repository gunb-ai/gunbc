// A CLAIM RUN READS ONLY WHAT ITS OWN ENTRY DEMANDS.
//
// The claim route used to sit beside a whole-tree census: the pool's bare-reference provider walk,
// the closure-name census over every module under the root, and the pool-wide bare-reference
// admission pass. Those answered a name a module never imported, so a run paid to read and parse
// files it did not demand, and a name outside the entry's closure resolved anyway. This file holds
// the refusals that replace that behaviour and the verdicts that must not move:
//
//   * a bare reference only the census could answer REFUSES (`not found in scope`), located at
//     the file and line that read it;
//   * a module stored off the path its header declares REFUSES, naming both paths;
//   * a run reads NO source file outside its declared import closure, witnessed by the read-set
//     receipt `gunbc.design_ruling::seed_read_set_receipt_is_admitted` admits as a seed fact;
//   * POSITIVE CONTROLS, one per route the retirement leaves: an import-closed claim still selects
//     and HOLDS, so none of the refusals above is a refusal that fires on everything; and a bare
//     TYPE declared by an ANCESTOR module still binds, the ancestor having been located by the
//     layout rule rather than by a name search over the tree. Deleting the step that loads that
//     ancestor (`extend_with_layout_ancestor_declarers`) turns that control red and leaves the two
//     refusals green — the pair is the discrimination, not either one alone.
//
// EVERY SPECIMEN SITS UNDER A GOVERNED ROOT (`dag/test/claim/`), the way
// `v1_compiler.cli_run.demand_acquire`'s own fixtures do, because the governed layout is what the
// route loads by: a custom root supplies a census by design (its storage paths need not follow
// names), and a census read there is the acquisition's declared behaviour, not the debt this file
// retires. Each package is created for the test and removed when it drops.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static FIXTURE: AtomicUsize = AtomicUsize::new(0);
static READ_SET_LOCK: Mutex<()> = Mutex::new(());

struct GovernedPackage {
    dir: PathBuf,
    module: String,
    /// Files this fixture owns OUTSIDE its package directory (an ancestor declarer sits at the
    /// layout path its NAME demands, which is a sibling of the directory). Dropped with the package.
    extra: std::cell::RefCell<Vec<PathBuf>>,
}

impl GovernedPackage {
    fn create(stem: &str) -> Self {
        let parent = workspace_root().join("dag/test/claim");
        for _ in 0..64 {
            let name = format!(
                "{stem}_{}_{}",
                std::process::id(),
                FIXTURE.fetch_add(1, Ordering::Relaxed)
            );
            let dir = parent.join(&name);
            match std::fs::create_dir(&dir) {
                Ok(()) => {
                    return GovernedPackage {
                        dir,
                        module: format!("test.claim.{name}"),
                        extra: std::cell::RefCell::new(Vec::new()),
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture package {}: {e}", dir.display()),
            }
        }
        panic!(
            "no unclaimed fixture package name under {}",
            parent.display()
        );
    }

    /// `dag/test/claim/<name>` -- the workspace-relative path the read-set receipt spells.
    fn rel_suffix(&self) -> String {
        self.dir
            .strip_prefix(workspace_root())
            .unwrap_or(self.dir.as_path())
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// The package directory's own name, unique per test run.
    fn stem(&self) -> String {
        self.dir
            .file_name()
            .expect("a fixture package has a name")
            .to_string_lossy()
            .into_owned()
    }

    fn write(&self, file: &str, body: &str) {
        std::fs::write(self.dir.join(file), body).expect("fixture claim source");
    }

    /// Write the package's ANCESTOR module: the file at the layout path the package's own module
    /// NAME demands (`dag/test/claim/<stem>.dag`, a sibling of the package directory). The claim
    /// route reaches it only through the layout rule, never through the selection walk, which is
    /// what makes a run that binds a name declared there a witness to layout demand.
    fn write_ancestor(&self, body: &str) {
        let path = self.dir.with_extension("dag");
        std::fs::write(&path, body).expect("fixture ancestor source");
        self.extra.borrow_mut().push(path);
    }
}

impl Drop for GovernedPackage {
    fn drop(&mut self) {
        for path in self.extra.borrow().iter() {
            let _ = std::fs::remove_file(path);
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn workspace_root() -> PathBuf {
    v1_compiler::cli_run::workspace_root()
}

// `package` is the fixture's module prefix (its directory), `selected` the one member whose claims
// the run takes. Selection walks the named package's directory; that walk is discovery, and it is
// where an off-layout header is caught.
fn run_members(
    package: &str,
    selected: &str,
) -> Result<Vec<v1_compiler::cli_run::ClaimRouteMember>, String> {
    std::env::set_current_dir(workspace_root()).expect("enter workspace");
    let roots = v1_compiler::cli_run::witness_layer_roots();
    v1_compiler::cli_run::run_claims(
        &v1_compiler::cli_run::DemandAcquisition::for_claims(&roots)?,
        &[v1_compiler::cli_run::ClaimSelectionScope {
            module_segments: package.split('.').map(|s| s.to_string()).collect(),
            beneath: true,
        }],
        &|module| module == selected,
        &|_, _| true,
        v1_compiler::v1_interpreter::ExecutionMode::Hermetic,
        None,
        None,
    )
}

fn run(package: &str, selected: &str) -> Result<usize, String> {
    run_members(package, selected).map(|members| {
        members
            .iter()
            .filter(|m| {
                matches!(
                    m.outcome,
                    v1_compiler::cli_run::ClaimMemberOutcome::Evaluated(
                        v1_compiler::cli_run::ClaimOutcome::Pass
                    )
                )
            })
            .count()
    })
}

// THE RED THE CENSUS USED TO ANSWER. The provider is a real module at its own layout path in the
// same governed root, and the entry calls its function with a bare name no import declares. The
// only thing that ever resolved this name was the pool-wide provider walk, which read that file
// because it sat under the same root. With the census gone the name is unbound WHERE IT IS READ,
// and the refusal locates the reading file rather than the missing provider.
#[test]
fn a_bare_reference_only_the_census_could_answer_refuses_and_locates_the_read() {
    let entry = GovernedPackage::create("zz_census_entry");
    let provider = GovernedPackage::create("zz_census_provider");
    entry.write(
        "entry.dag",
        &format!(
            "module {}.entry\n\ntest fn zz_claim() -> Bool {{\n  zz_provider_fn() == 7\n}}\n",
            entry.module
        ),
    );
    provider.write(
        "provider.dag",
        &format!(
            "module {}.provider\n\nfn zz_provider_fn() -> Int {{ 7 }}\n",
            provider.module
        ),
    );
    let refusal = match run_members(&entry.module, &format!("{}.entry", entry.module)) {
        Err(err) => {
            assert!(
                err.contains("entry.dag:"),
                "the refusal must locate the file the name was read in: {err}"
            );
            assert!(
                err.contains("not found in scope"),
                "the refusal must name the cause as a name nothing binds: {err}"
            );
            return;
        }
        Ok(members) => {
            assert_eq!(
                members.len(),
                1,
                "the selection is one claim: {:?}",
                members
                    .iter()
                    .map(|m| m.function.clone())
                    .collect::<Vec<_>>()
            );
            match &members[0].outcome {
                v1_compiler::cli_run::ClaimMemberOutcome::Unresolved(refusal) => {
                    refusal.message().to_string()
                }
                other => panic!(
                    "a bare reference no import declares must refuse as unbound; it reached \
                     {other:?} — the whole-tree census is answering names the entry never demanded"
                ),
            }
        }
    };
    assert!(
        refusal.contains("entry.dag:"),
        "the refusal must locate the file the name was read in, with its line: {refusal}"
    );
    assert!(
        refusal.contains("not found in scope"),
        "the refusal must name the cause as a name nothing binds: {refusal}"
    );
}

// THE OTHER PATH IS STATED, NOT IMPLIED: the same two packages, and the entry NAMES its declarer.
// That claim selects and holds, so the red above refuses the missing import and not the shape of
// the route.
#[test]
fn the_same_pair_with_a_declared_import_holds_on_the_demand_route() {
    let entry = GovernedPackage::create("zz_declared_entry");
    let provider = GovernedPackage::create("zz_declared_provider");
    entry.write(
        "entry.dag",
        &format!(
            "module {}.entry\nimport {}.provider {{ zz_provider_fn }}\n\ntest fn zz_claim() -> Bool {{\n  zz_provider_fn() == 7\n}}\n",
            entry.module, provider.module
        ),
    );
    provider.write(
        "provider.dag",
        &format!(
            "module {}.provider\n\nfn zz_provider_fn() -> Int {{ 7 }}\n",
            provider.module
        ),
    );
    assert_eq!(
        run(&entry.module, &format!("{}.entry", entry.module))
            .expect("an import-closed claim must not refuse"),
        1
    );
}

// THE READ-SET RECEIPT, AT THE GRAIN OF THE CLAIM. One entry, one declared import in another
// package, and a DECOY package nothing references: a well-formed module the census read and indexed
// on every run because a census has no reason to skip a file. The receipt records every filesystem
// fact the acquisition consumed, so the decoy's absence is the observation and the entry's and the
// provider's presence are the control — a receipt that recorded nothing would satisfy the decoy
// assertion and fail this one.
#[test]
fn a_claim_run_reads_no_source_file_outside_its_closure() {
    let entry = GovernedPackage::create("zz_readset_entry");
    let provider = GovernedPackage::create("zz_readset_provider");
    let decoy = GovernedPackage::create("zz_readset_decoy");
    entry.write(
        "entry.dag",
        &format!(
            "module {}.entry\nimport {}.provider {{ zz_provider_fn }}\n\ntest fn zz_claim() -> Bool {{\n  zz_provider_fn() == 7\n}}\n",
            entry.module, provider.module
        ),
    );
    provider.write(
        "provider.dag",
        &format!(
            "module {}.provider\n\nfn zz_provider_fn() -> Int {{ 7 }}\n",
            provider.module
        ),
    );
    decoy.write(
        "decoy.dag",
        &format!(
            "module {}.decoy\n\nfn zz_unrelated() -> Int {{ 1 }}\n",
            decoy.module
        ),
    );
    let _serial = READ_SET_LOCK
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let out: PathBuf = workspace_root().join("target/gunbc_claim_closure_readset_receipt.txt");
    let _ = std::fs::remove_file(&out);
    std::env::set_var("GUNBC_READ_SET_OUT", &out);
    let run = run(&entry.module, &format!("{}.entry", entry.module));
    std::env::remove_var("GUNBC_READ_SET_OUT");
    let passed = run.expect("an import-closed claim must not refuse");
    assert_eq!(passed, 1, "the control claim must have run");
    let receipt = std::fs::read_to_string(&out).expect("the read-set receipt was written");
    let files: Vec<String> = receipt
        .lines()
        .filter_map(|line| line.strip_prefix("file "))
        .map(|p| p.to_string())
        .collect();
    assert!(
        files
            .iter()
            .any(|p| p.ends_with(&format!("{}/entry.dag", entry.rel_suffix()))),
        "the entry is a demand: {receipt}"
    );
    assert!(
        files
            .iter()
            .any(|p| p.ends_with(&format!("{}/provider.dag", provider.rel_suffix()))),
        "the declared import is a demand: {receipt}"
    );
    assert!(
        !files.iter().any(|p| p.contains(&decoy.stem())),
        "a file outside the declared closure was READ: {receipt}"
    );
}

// A MODULE STORED OFF ITS LAYOUT PATH REFUSES, NAMING BOTH PATHS. Paths follow names on this route,
// so the acquisition asks the layout where a module lives; a header that contradicts its own path
// has no answer to give, and the refusal must carry the path it stored and the name it declared.
// This is the claim-route grain of the refusal `v1_compiler.cli_run.demand_acquire`'s own control
// pins at the acquisition seam.
#[test]
fn a_module_stored_off_its_layout_path_refuses_naming_both_paths() {
    let package = GovernedPackage::create("zz_offlayout");
    package.write(
        "member.dag",
        &format!(
            "module {}.member\n\ntest fn zz_claim() -> Bool {{\n  true\n}}\n",
            package.module
        ),
    );
    package.write(
        "stray.dag",
        "module test.claim.zz_a_different_place_entirely\n",
    );
    let err = run(&package.module, &format!("{}.member", package.module))
        .expect_err("a module stored off its layout path must refuse");
    assert!(
        err.contains("cause=ModuleOffLayoutPath"),
        "the refusal must name its cause: {err}"
    );
    assert!(
        err.contains("module=test.claim.zz_a_different_place_entirely"),
        "the refusal must name the declared module: {err}"
    );
    assert!(
        err.contains("path=") && err.contains("stray.dag"),
        "the refusal must name the stored path: {err}"
    );
    assert!(
        Path::new(&package.dir).join("stray.dag").exists(),
        "the specimen is on disk"
    );
}

// THE POSITIVE SIDE OF THAT REFUSAL: WHAT THE LAYOUT RULE DOES ANSWER.
//
// A bare name is not bound by asking the tree who declares it — that was the census, and the test
// above pins its absence. It is bound by the rule the corpus is written under: a bare reference may
// bind at any PROPER ANCESTOR of the using module, and an ancestor is a MODULE, so the route finds
// it the way it finds every module — by the layout path its name demands. The ancestor here is the
// package's own module, stored where `gunbc.source_layout` puts `test.claim.<stem>`: beside the
// package directory, OUTSIDE the selection walk. Nothing but the layout rule can bring that file
// into the run — no import declares the name, no call edge points at it, and the selection walk
// never sees the file — so a run that holds is a witness that the claim route loaded by layout
// demand, and a run that refuses `unresolved type` is the witness that this is the only thing
// loading it. Delete `extend_with_layout_ancestor_declarers` and this goes red while the refusal
// above stays green: the two together are the discrimination, not either alone.
#[test]
fn a_bare_type_binds_to_the_ancestor_declarer_the_layout_rule_locates() {
    let package = GovernedPackage::create("zz_ancestor_type");
    package.write_ancestor(&format!(
        "module {}\n\ntype ZzAncestorRecord {{ value: Int }}\n",
        package.module
    ));
    package.write(
        "member.dag",
        &format!(
            "module {}.member\n\ntest fn zz_claim() -> Bool {{\n  ZzAncestorRecord {{ value: 1 }}.value == 1\n}}\n",
            package.module
        ),
    );
    let selected = format!("{}.member", package.module);
    let passed = run(&package.module, &selected)
        .unwrap_or_else(|err| panic!("the ancestor declarer must reach the run by layout: {err}"));
    assert_eq!(
        passed, 1,
        "the one claim must PASS, which is what a bound type looks like"
    );
}
