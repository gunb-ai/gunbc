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

mod claim;
use claim::{create_package, held_count, run_members};
use std::{cell::Cell, fs, io::Write, path::PathBuf};
use v1_compiler::cli_run::ClaimMemberOutcome;

struct GovernedPackage {
    dir: PathBuf,
    module: String,
    ancestor: Cell<bool>,
}

impl GovernedPackage {
    fn create(stem: &str) -> Self {
        let (dir, module) = create_package("claim", stem);
        Self {
            dir,
            module,
            ancestor: Cell::new(false),
        }
    }

    fn rel_suffix(&self) -> String {
        format!("dag/{}", self.module.replace('.', "/"))
    }

    fn write(&self, file: &str, body: &str) {
        fs::write(self.dir.join(file), body).expect("fixture claim source");
    }

    /// A package's ancestor sits beside its directory. Own it only after exclusive creation.
    fn write_ancestor(&self, body: &str) {
        let mut file = fs::File::create_new(self.dir.with_extension("dag")).expect("new ancestor");
        self.ancestor.set(true);
        file.write_all(body.as_bytes())
            .expect("fixture ancestor source");
    }
}

impl Drop for GovernedPackage {
    fn drop(&mut self) {
        if self.ancestor.get() {
            let _ = fs::remove_file(self.dir.with_extension("dag"));
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
}

fn pair(import: bool) -> (GovernedPackage, GovernedPackage) {
    let entry = GovernedPackage::create("zz_entry");
    let provider = GovernedPackage::create("zz_provider");
    let import = if import {
        format!("import {}.provider {{ zz_provider_fn }}\n", provider.module)
    } else {
        String::new()
    };
    entry.write(
        "entry.dag",
        &format!(
            "module {}.entry\n{import}\ntest fn zz_claim() -> Bool {{\n  zz_provider_fn() == 7\n}}\n",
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
    (entry, provider)
}

// Walk the named package, then select one member. Discovery must reject an off-layout sibling.
fn run(package: &GovernedPackage, member: &str) -> Result<usize, String> {
    let selected = format!("{}.{member}", package.module);
    run_members(&package.module, true, &|m| m == selected, None, None).map(|v| held_count(&v))
}

// THE RED THE CENSUS USED TO ANSWER. The provider is a real module at its own layout path in the
// same governed root, and the entry calls its function with a bare name no import declares. The
// only thing that ever resolved this name was the pool-wide provider walk, which read that file
// because it sat under the same root. With the census gone the name is unbound WHERE IT IS READ,
// and the refusal locates the reading file rather than the missing provider.
#[test]
fn a_bare_reference_only_the_census_could_answer_refuses_and_locates_the_read() {
    let (entry, _provider) = pair(false);
    let selected = format!("{}.entry", entry.module);
    let refusal = match run_members(&entry.module, true, &|m| m == selected, None, None) {
        Err(err) => err,
        Ok(members) => {
            assert_eq!(members.len(), 1, "{members:?}");
            match &members[0].outcome {
                ClaimMemberOutcome::Unresolved(refusal) => refusal.message().to_string(),
                other => {
                    panic!("a bare reference without an import must be unbound, got {other:?}")
                }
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
    let (entry, _provider) = pair(true);
    assert_eq!(
        run(&entry, "entry").expect("an import-closed claim must not refuse"),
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
    let (entry, provider) = pair(true);
    let decoy = GovernedPackage::create("zz_readset_decoy");
    decoy.write(
        "decoy.dag",
        &format!(
            "module {}.decoy\n\nfn zz_unrelated() -> Int {{ 1 }}\n",
            decoy.module
        ),
    );
    let out = entry.dir.join("acquisition.reads");
    let selected = format!("{}.entry", entry.module);
    let members = run_members(&entry.module, true, &|m| m == selected, None, Some(&out))
        .expect("an import-closed claim must not refuse");
    assert_eq!(held_count(&members), 1, "the control claim must have run");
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
        !files
            .iter()
            .any(|p| p.contains(decoy.dir.file_name().unwrap().to_str().unwrap())),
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
    let err = run(&package, "member").expect_err("a module stored off its layout path must refuse");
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
        package.dir.join("stray.dag").exists(),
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
    let passed = run(&package, "member")
        .unwrap_or_else(|err| panic!("the ancestor declarer must reach the run by layout: {err}"));
    assert_eq!(
        passed, 1,
        "the one claim must PASS, which is what a bound type looks like"
    );
}
