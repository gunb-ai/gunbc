//! Derived membership for the one-row-per-file ledgers: `gunbc.recurring_failure_mode.roster`,
//! `gunbc.rung_drop.roster`, `gunbc.guarantee_stall.roster` and `gunbc.layout_namespace_row.roster`
//! (`DERIVED_ROW_ROSTERS`).
//!
//! Row files under each row directory are the authority. A hand-appended roster list is a second
//! authoring of the same membership -- the rung-drop list was one until it was cut over to this
//! fold, and a drop absent from it was absent from `docs/design-rung-drops.md`.
//!
//! MEMBERSHIP IS SELECTED BY RESOLVED DECLARATION IDENTITY, NOT BY A LINE'S SPELLING. A sibling
//! file is a member exactly when the type in its own `data <stem>: T =` head denotes the ledger's
//! row type: either the ledger's dotted path `row_module.row_type` taken as written, or the bare
//! `row_type` bound through that file's own imports -- resolved with the per-file parse authority
//! `entry_resolve::parsed_file_references_in_tree` (the one acquisition already uses), never a
//! graph resolver and never a second type printer. A helper module beside the rows
//! (`gunbc.rung_drop.shared_capability`, `gunbc.rung_drop.standing`,
//! `gunbc.guarantee_stall.roster_pins`) whose head is absent or names another type (e.g.
//! `List<GuaranteeStall>`) selects nothing, and the parser is never run on it. A rows-only ledger
//! (`rows_only`) whose directory holds a file that selects no row is a located refusal at
//! acquisition, not a silently shortened roster; a ledger that carries helpers admits its
//! non-selecting files without refusing them.
//!
//! THE ROSTER IS CONTRIBUTED TO THE COMPILER'S INPUT IN MEMORY; NOTHING IS WRITTEN. Every walk
//! that acquires a source population (`collect_dag_files_result`, `collect_dag_files_tolerant`,
//! `main.rs` `collect_dag_files`, `compiler_tests` `collect_dag_recursive`, and
//! `run_dag_parse_sweep`, the required-CI parse phase) hands each directory's listing to
//! `acquire_dir_files`, which returns `AcquiredDag` sources: the listed files, plus -- for a row
//! directory -- the roster rendered from the sibling contents that same call read. So
//! `compiler_sources = acquired_sources + derive_rosters(acquired_sources)`, from one read of the
//! rows, and the parse sweep, the module indexes and entry lookup see one population. The parse
//! sweep is load-bearing: modules import each roster (`gunbc.design_ledgers`,
//! `gunbc.ledger_row_coherence`, and for rung drops `gunbc.rung_drop.standing` and its readers),
//! and the parse join reads that module from the sweep index, or reports `RosterModuleAbsent`.
//!
//! An earlier realization wrote a gitignored `roster.dag` into the row directory on every walk.
//! That made every invocation dirty its own checkout, so deploy candidate admission refused the
//! checkout the deploy was about to admit. A physical file at the reserved identity now REFUSES,
//! located; it is never consumed, overridden or deleted by the loader.
//!
//! An empty list is a different state — a present `= []` — and only arises if the directory
//! contains no sibling row files. A `read_dir` or dirent error refuses the collect; an unreadable
//! row file or a `.dag` file whose stem is not utf-8 refuses rather than being dropped from the
//! list. Because the selector resolves the head instead of matching a spelling, a row compiled as
//! the row type is not omitted for how its head is written. No arm is a silent zero.
//!
//! This host fold realizes a capability the substrate lacks (directory enumeration sufficient to
//! bind each sibling as a typed value). Dissolution: declaration-value binding over the declared
//! population, same grounding as `gunbc.guarantee_stall.roster_re_enumerates_its_own_rows_stall`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const ROSTER_BASENAME: &str = "roster.dag";

/// One ledger whose membership is the set of row files in one directory.
///
/// `row_dir_rel` is `row_module` with `/` for `.`, and `roster_module` is `row_module` plus the
/// `ROSTER_BASENAME` stem; both compositions are asserted by
/// `the_roster_module_is_the_row_module_plus_the_roster_stem` and
/// `row_dir_is_the_modeled_module_home_not_a_bare_folder_name` rather than constructed, because
/// `concat!` takes literal tokens and these are consts.
///
/// ONE SPELLING, BECAUSE `rostered_row_join` LOOKS THE ROSTER MODULE UP BY NAME.
/// `ENROLLED_ROW_TYPES` carries each roster's module identity from this table and
/// `run_rostered_row_join` resolves it with `index_get(index, enrolled.roster_module)` against the
/// module header `render_roster` RENDERS. A divergence fails closed as the typed, located
/// `RosterModuleAbsent` finding.
///
/// THOSE ASSERTIONS ARE NOT A WALL, AND THE RUNG IS 1 -- MITIGATION. They are `#[cfg(test)]` under
/// `repo_self_test_command`, which no CI step runs (`gunbc.rung_drop`
/// `rust_unit_tests_off_the_merge_path`). Next-rung trigger: the parts composable in a const
/// context, which makes a second spelling unconstructible rather than assert-checked.
pub struct DerivedRowRoster {
    pub row_module: &'static str,
    pub row_dir_rel: &'static str,
    pub row_type: &'static str,
    pub roster_module: &'static str,
    pub roster_declaration: &'static str,
    /// Does this ledger's row directory hold row files ONLY? When true, a file there that declares
    /// no row of `row_type` is a refusal at derivation; when false the directory also holds helper
    /// modules (`gunbc.rung_drop.shared_capability`, `gunbc.guarantee_stall.roster_pins`,
    /// `gunbc.integration_concern.reading`, ...) whose absence of a row is legitimate. The set is
    /// what a listing of each directory on main established, not a remembered claim.
    pub rows_only: bool,
}

pub const RECURRING_FAILURE_MODE: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.recurring_failure_mode",
    row_dir_rel: "gunbc/recurring_failure_mode",
    row_type: "RecurringFailureMode",
    roster_module: "gunbc.recurring_failure_mode.roster",
    roster_declaration: "recurring_failure_mode_roster",
    rows_only: true,
};

pub const RUNG_DROP: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.rung_drop",
    row_dir_rel: "gunbc/rung_drop",
    row_type: "RungDrop",
    roster_module: "gunbc.rung_drop.roster",
    roster_declaration: "rung_drop_roster",
    rows_only: false,
};

pub const GUARANTEE_STALL: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.guarantee_stall",
    row_dir_rel: "gunbc/guarantee_stall",
    row_type: "GuaranteeStall",
    roster_module: "gunbc.guarantee_stall.roster",
    roster_declaration: "guarantee_stall_roster",
    rows_only: false,
};

/// The namespace rows of the storage layout, one row file per source tree (gunbc's own, and the
/// one a calling repository's `dag/` brings when it is judged by gunbc's gate). The `.dag` authority
/// for this row is `gunbc.source_layout` `layout_derived_rosters`; this const is its seed realization,
/// enumerated in `gunbc.derived_row_roster_seed_growth`.
pub const LAYOUT_NAMESPACE_ROW: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.layout_namespace_row",
    row_dir_rel: "gunbc/layout_namespace_row",
    row_type: "LayoutNamespaceRow",
    roster_module: "gunbc.layout_namespace_row.roster",
    roster_declaration: "layout_namespace_row_roster",
    rows_only: true,
};

/// The integration concern register, one row file per concern under `dag/gunbc/integration_concern/`.
/// The `.dag` authority for this row is `gunbc.source_layout` `layout_derived_rosters`; this const is
/// its seed realization, enumerated in `gunbc.derived_row_roster_seed_growth`. The enrollment is the
/// dissolution of the disclosure in `gunbc.integration_concern`'s module header: the register's rows
/// shared ONE file and one hand-appended list line, so any two lanes recording a concern conflicted,
/// which is the trigger that header named.
pub const INTEGRATION_CONCERN: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.integration_concern",
    row_dir_rel: "gunbc/integration_concern",
    row_type: "IntegrationConcern",
    roster_module: "gunbc.integration_concern.roster",
    roster_declaration: "integration_concern_roster",
    rows_only: false,
};

pub const PLAN_PIECE: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.planning.piece",
    row_dir_rel: "gunbc/planning/piece",
    row_type: "Piece",
    roster_module: "gunbc.planning.piece.roster",
    roster_declaration: "piece_roster",
    rows_only: true,
};

pub const PLAN_RESULT: DerivedRowRoster = DerivedRowRoster {
    row_module: "gunbc.planning.result",
    row_dir_rel: "gunbc/planning/result",
    row_type: "Result",
    roster_module: "gunbc.planning.result.roster",
    roster_declaration: "result_roster",
    rows_only: true,
};

pub const DERIVED_ROW_ROSTERS: [&DerivedRowRoster; 7] = [
    &RECURRING_FAILURE_MODE,
    &RUNG_DROP,
    &GUARANTEE_STALL,
    &LAYOUT_NAMESPACE_ROW,
    &INTEGRATION_CONCERN,
    &PLAN_PIECE,
    &PLAN_RESULT,
];

/// The failure-mode ledger's parts, read by `rostered_row_join`'s file-to-roster join, which is
/// specific to that ledger: its directory holds rows only, so every file must be a member. The
/// rung-drop directory also holds helper modules, so for it the type-selected membership and the
/// parse join's `DeclaredNotRostered` are the whole check.
pub const ROW_MODULE: &str = RECURRING_FAILURE_MODE.row_module;
pub const ROSTER_MODULE: &str = RECURRING_FAILURE_MODE.roster_module;
pub const ROW_DIR_REL: &str = RECURRING_FAILURE_MODE.row_dir_rel;

/// Which derived roster, if any, `rel` IS -- under any sweep root.
///
/// THE ROSTER HAS NO BASE SIDE IN A DIFF, WHICH IS THE WHOLE REASON THIS PREDICATE EXISTS.
/// The module has no file -- it is contributed in memory on the read path -- so it never appears in
/// `git diff --name-status` — and a baseline reconstructed by dropping only the paths the diff
/// TOUCHED therefore inherits the HEAD's roster bytes as the BASE's. That inheritance made a
/// row append report a binding the base already spelled (`base {} -> head {row}` on a key
/// present both sides) and, worse, made the module's own source read as UNCHANGED, so the
/// authorship discriminator answered false and an ordinary append classified
/// `NewPoolCoincidenceResolution` — a pool coincidence, caused elsewhere, for a name the roster
/// itself imports. Every future append would have blocked identically.
fn derived_roster_at(rel: &str) -> Option<(&'static DerivedRowRoster, &str)> {
    DERIVED_ROW_ROSTERS.iter().find_map(|roster| {
        let suffix = format!("/{}/{ROSTER_BASENAME}", roster.row_dir_rel);
        rel.strip_suffix(&suffix).map(|root| (*roster, root))
    })
}

pub fn is_derived_roster_path(rel: &str) -> bool {
    derived_roster_at(rel).is_some()
}

/// The sweep-root prefix of a derived roster path: `dag/gunbc/recurring_failure_mode/roster.dag`
/// -> `dag`. `None` when `rel` is not a roster path.
pub fn roster_root_prefix(rel: &str) -> Option<&str> {
    derived_roster_at(rel).map(|(_, root)| root)
}

/// The roster that `roster_rel` would derive from an ARBITRARY path listing rather than from the
/// filesystem — the base tree's answer, rendered by the SAME function the head acquisition uses, so there is
/// one authority for the roster's bytes and not a second reconstruction beside it.
///
/// `paths` is a repo-relative listing (`git ls-tree -r --name-only <base>`) and `read` returns a
/// listed file's content at that same revision, because membership is selected by declared type
/// and a stem alone does not say whether its file declares a row. Returns `Ok(None)` when
/// `roster_rel` is not a derived roster or the listing carries NO row files there: that is the
/// roster module being genuinely absent at the base, which is a different state from a present
/// empty list and must not be fabricated as one. A failed read refuses rather than shortening the
/// list.
pub fn roster_from_path_listing<'a>(
    roster_rel: &str,
    paths: impl IntoIterator<Item = &'a str>,
    read: impl Fn(&str) -> Result<String, String>,
) -> Result<Option<String>, String> {
    let Some((roster, root)) = derived_roster_at(roster_rel) else {
        return Ok(None);
    };
    let dir = format!("{root}/{}/", roster.row_dir_rel);
    let mut names: Vec<String> = Vec::new();
    for rel in paths {
        let Some(rest) = rel.strip_prefix(&dir) else {
            continue;
        };
        if rest.contains('/') {
            continue;
        }
        let Some(stem) = rest.strip_suffix(".dag") else {
            continue;
        };
        if stem == "roster" {
            continue;
        }
        let content = read(rel)?;
        if matches!(
            admit_row_file(rel, &content, stem, roster)?,
            RowAdmission::Member
        ) {
            names.push(stem.to_string());
        }
    }
    if names.is_empty() {
        return Ok(None);
    }
    names.sort();
    Ok(Some(render_roster(roster, &names)))
}

/// The authored annotation head the source binds under its own stem: the `T` in
/// `data <stem> : <T> =`, or `None` when the file has no top-level `data <stem> ... =`.
/// Line-based like the fold it replaces; every production row file is single-line headed.
/// Whitespace before the `:` is legal, so the bound name is read as its own token rather than
/// by an exact `data <stem>:` prefix that a legal `data <stem> :` would silently miss.
fn declared_head_under_stem(source: &str, stem: &str) -> Option<String> {
    for line in source.lines() {
        let line = line.trim_start();
        let Some(after_data) = line.strip_prefix("data ") else {
            continue;
        };
        let Some(colon) = after_data.find(':') else {
            continue;
        };
        if after_data[..colon].trim() != stem {
            continue;
        }
        let after_colon = &after_data[colon + 1..];
        if let Some(eq) = after_colon.find('=') {
            let head = after_colon[..eq].trim();
            if !head.is_empty() {
                return Some(head.to_string());
            }
        }
    }
    None
}

/// Admit a row file into `roster` by RESOLVED declaration identity, not a line's spelling. The
/// file's `data <stem> : T =` head selects the ledger exactly when it denotes `row_module.row_type`:
/// either the ledger's own dotted path `row_module.row_type` taken as written, or the bare
/// `row_type` actually BOUND through THIS file's own imports -- selected by name from the ledger
/// module (or brought in by a whole-ledger import) and not shadowed by a same-named local
/// declaration. Module presence alone does not bind a bare head: a file that imports the ledger for
/// some other name and takes the row type from a foreign module selects nothing. The binding reads
/// the selected names and the wildcard flag from the existing per-file parse authority
/// (`entry_resolve::parse_module_node_located` + `v1_std_core::module_imports`/`import_is_all`, and
/// the local-shadowing census from `parsed_file_references_in_tree`, as acquisition already does),
/// never a graph resolver and never a second type printer. A helper module (whose head is absent, or
/// a different type such as `List<GuaranteeStall>`) selects nothing and the parser is never run on it.
fn row_selects_ledger(
    rel: &str,
    source: &str,
    stem: &str,
    roster: &DerivedRowRoster,
) -> Result<bool, String> {
    let Some(head) = declared_head_under_stem(source, stem) else {
        return Ok(false);
    };
    if head == format!("{}.{}", roster.row_module, roster.row_type) {
        return Ok(true);
    }
    if head == roster.row_type {
        let module_path = super::extract_module_path(source).ok_or_else(|| {
            format!(
                "{rel}: {} row file binds a bare `{}` head but declares no module header to bind it from",
                roster.row_module, roster.row_type
            )
        })?;
        let (tree, lines) = super::entry_resolve::parse_module_node_located(rel, source)?;
        let mut owns = |_module: &str| true;
        let refs = super::entry_resolve::parsed_file_references_in_tree(
            &module_path,
            &mut owns,
            &tree,
            &lines,
        )
        .map_err(|e| {
            format!(
                "{rel}: cannot read the {} row file's imports to bind its `{}` head ({e})",
                roster.row_module, roster.row_type
            )
        })?;
        // Local shadowing: the file declares its OWN top-level name equal to the row type, so the
        // bare head denotes that declaration and never the ledger's row type. The population is the
        // module's TOP-LEVEL declarations (`module_declared`, collected from item names only), NOT
        // `self_declared` -- the latter unions every declaration's TYPE PARAMETERS, so an unrelated
        // `fn identity<GuaranteeStall>(..)` would wrongly shadow a legitimate ledger import used by
        // a sibling row elsewhere in the file. A type parameter is bound only inside its own
        // declaration's scope, so it cannot shadow a sibling row's bare head.
        if refs.module_declared.contains(roster.row_type) {
            return Ok(false);
        }
        // Decide the bare head's binding by the compiler's own direct-import precedence: the LAST
        // import in source order that makes the row type visible wins, and the head binds to that
        // import's module (later import wins, `src/v1/04_infer.dag`
        // `direct_import_export_precedence_note`; overlay arm `interface_env_for_import` ->
        // `map_get(export_surface.str_bindings, name)`, `Absent => acc`,
        // `src/v1/stage0/src/v1_compiler_infer.rs`). We reuse that reading over the imports this file
        // already parses -- no second precedence rule. An import makes the head visible DEFINITIVELY
        // when it is a braced import whose selections name the row type (readable from this file), or
        // a WHOLE-MODULE import of the LEDGER (the census premise is that the ledger exports its own
        // row type). A WHOLE-MODULE import of a FOREIGN module makes the head visible exactly when that
        // module EXPORTS the row type -- which the seed cannot observe, because it reads only this
        // file and the native reader needs a resolved `Rc<TypeEnv>` that does not exist before the
        // census (`entry_resolve::parsed_file_references_in_tree` answers before any declaration
        // index, and the per-directory census is handed no foreign source). Such a foreign wildcard is
        // therefore never decisive on its own.
        // Walk the imports once, in precedence order, recording the highest-precedence DEFINITIVE
        // binding (its module and position) and the highest-precedence FOREIGN-WILDCARD position. The
        // binding is undecidable ONLY when a foreign wildcard OUTRANKS every definitive binding: then
        // the winning position is one whose export surface we cannot read, and enrolling (over-claim a
        // row the compiler may bind elsewhere -- a silent widen) and skipping (the silent drop this
        // census exists to prevent) are both guesses, so the census REFUSES, named and located. When a
        // definitive binding outranks every foreign wildcard it wins outright -- the later import takes
        // precedence regardless of what the earlier wildcard exports -- and the row enrolls exactly when
        // that winner is the ledger. A whole-module import OF THE LEDGER is definitive for the same
        // reason it is decidable (it brings the head from the ledger). No ledger row directory carries
        // a foreign whole-module import today, so this refuses nothing now and stops visibly the day
        // one lands. (A census-time module->declared-names map -- the capability filed on the
        // integration_concern row -- is what would turn the refusal into a faithful decision.)
        let imports = crate::v1_std_core::module_imports(tree.clone());
        let mut last_definitive_name: Option<String> = None;
        let mut last_definitive_index: isize = -1;
        let mut last_foreign_wildcard_index: isize = -1;
        let mut last_foreign_wildcard_name: Option<String> = None;
        for (index, import) in imports.iter().enumerate() {
            let is_all = crate::v1_std_core::import_is_all(import.clone());
            if is_all && import.name != roster.row_module {
                last_foreign_wildcard_index = index as isize;
                last_foreign_wildcard_name = Some(import.name.clone());
                continue;
            }
            let names_head = import
                .children
                .iter()
                .any(|selected| selected.name == roster.row_type);
            if is_all || names_head {
                last_definitive_index = index as isize;
                last_definitive_name = Some(import.name.clone());
            }
        }
        if last_foreign_wildcard_index > last_definitive_index {
            return Err(format!(
                "{rel}: bare `{}` head sits beside a foreign whole-module `import {}` that outranks \
                 every definitive binding; the census reads only this file and cannot observe that \
                 module's export surface, so it cannot tell whether the import binds the head. Qualify \
                 the head annotation to `{}.{}`, or brace the foreign import to name its selections (or \
                 read a census-time module->declared-names map) to decide it.",
                roster.row_type,
                last_foreign_wildcard_name.unwrap_or_default(),
                roster.row_module,
                roster.row_type,
            ));
        }
        let bound = last_definitive_name
            .map(|name| name == roster.row_module)
            .unwrap_or(false);
        return Ok(bound);
    }
    Ok(false)
}

/// THE ONE ADMISSION DECISION. Both the head directory walk (`acquire_dir_files`) and the base-tree
/// reconstruction (`roster_from_path_listing`) route every candidate file through this, so the two
/// arms cannot disagree about what is a row or about when a rows-only ledger refuses an unaccounted
/// file. `Member` enrolls the stem; `Skip` is a non-selecting file in a ledger that carries helpers;
/// an `Err` is a rows-only ledger refusing a file that selects no row, named and located.
enum RowAdmission {
    Member,
    Skip,
}

fn admit_row_file(
    rel: &str,
    content: &str,
    stem: &str,
    roster: &DerivedRowRoster,
) -> Result<RowAdmission, String> {
    if row_selects_ledger(rel, content, stem, roster)? {
        return Ok(RowAdmission::Member);
    }
    if roster.rows_only {
        return Err(format!(
            "{rel}: {} row directory holds row files only, but this file declares no \
             `data {stem}: {}` row (bare under a `{}` import, or as `{}`) -- a rows-only \
             ledger refuses an unaccounted file rather than silently shortening {}",
            roster.row_module,
            roster.row_type,
            roster.row_module,
            roster.row_type,
            roster.roster_module,
        ));
    }
    Ok(RowAdmission::Skip)
}

fn row_dir_roster(dir: &Path) -> Option<&'static DerivedRowRoster> {
    DERIVED_ROW_ROSTERS
        .iter()
        .copied()
        .find(|roster| dir.ends_with(Path::new(roster.row_dir_rel)))
}

/// One `.dag` source admitted into a compiler input population.
///
/// A walk over a source root yields these rather than bare paths, because one member of the
/// population -- each derived ledger roster -- has NO FILE: it is contributed in memory from the
/// sibling row contents the same walk acquired. A bare `PathBuf` for it would be a phantom that a
/// consumer's `read_to_string` turns into a missing-file error (or, worse, into whatever stale file
/// an older binary left there). So there is deliberately no `Deref<Target = Path>`: every consumer
/// reads through `read`, and the compiler refuses to build a consumer that reaches for the disk.
///
/// `content` is `Some` for every file this walk already had to read (the row-directory siblings
/// whose declared type selects membership) and for the derived roster, so the roster and the
/// compiler consume the SAME bytes; it is `None` for an ordinary file, read on demand.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct AcquiredDag {
    path: PathBuf,
    content: Option<String>,
    derived: bool,
}

impl AcquiredDag {
    pub fn on_disk(path: PathBuf) -> Self {
        AcquiredDag {
            path,
            content: None,
            derived: false,
        }
    }

    /// The module's location in the source tree. For a derived roster this is the reserved
    /// identity `<row dir>/roster.dag`, which no file occupies (`acquire_dir_files` refuses one).
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn is_derived(&self) -> bool {
        self.derived
    }

    pub fn read(&self) -> io::Result<String> {
        match &self.content {
            Some(content) => Ok(content.clone()),
            None => fs::read_to_string(&self.path),
        }
    }
}

/// Admit ONE directory's `.dag` files -- the walker's own listing of `dir`, any order -- into the
/// compiler input population, contributing the derived roster when `dir` is a ledger row
/// directory.
///
/// THIS NEVER WRITES. The roster is `render_roster` over the sibling rows' declared types, read
/// from the bytes this call acquired and handed to the compiler in the same population. Source
/// roots may be read-only; a second invocation sees the same tree the first one did.
///
/// A PHYSICAL FILE AT THE RESERVED IDENTITY REFUSES. Older binaries wrote `roster.dag` into the
/// row directory. Such a file is never consumed (it may be stale against the rows), never silently
/// overridden by the derived module (two sources for one module identity), and never deleted here
/// (source loading performs no cleanup) -- the refusal names it and its retirement.
/// An unreadable sibling or a non-utf8 stem also refuses, located, rather than shortening the list.
pub fn acquire_dir_files(dir: &Path, files: Vec<PathBuf>) -> Result<Vec<AcquiredDag>, String> {
    let Some(roster) = row_dir_roster(dir) else {
        return Ok(files.into_iter().map(AcquiredDag::on_disk).collect());
    };
    let mut out = Vec::with_capacity(files.len() + 1);
    let mut names = Vec::new();
    for path in files {
        let stem = path.file_stem().and_then(|n| n.to_str()).ok_or_else(|| {
            format!(
                "{}: {} row file has a non-utf8 stem; refusing to derive a shortened roster",
                path.display(),
                roster.row_module
            )
        })?;
        if path.file_name().and_then(|n| n.to_str()) == Some(ROSTER_BASENAME) {
            return Err(format!(
                "{}: a physical file occupies the reserved derived-roster module identity {} -- \
                 the roster is derived in memory from the sibling {} rows, so a file there is \
                 never consumed and never overridden. It is a legacy artifact of an older gunbc \
                 that wrote rosters into the checkout; retire it (remove the file) and re-run",
                path.display(),
                roster.roster_module,
                roster.row_type
            ));
        }
        // ONE ACQUISITION PER PHYSICAL ROW. The row directory's own fact is recorded by a walk that
        // acquires these very files, and the roster read used to walk the directory again right after
        // it, so every unchanged row left the disk twice in one run
        // (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once). The ledger answers
        // for that: a row this run already acquired, under the same size and modification time at the
        // same canonical path, is handed back and its fact is already recorded. Only a row nobody has
        // acquired yet -- or one that moved under this run -- is read, and only that read is recorded
        // with the bytes it consumed.
        let content = match super::demand_acquire::acquire_row_bytes(&path, || {
            fs::read_to_string(&path).map_err(|e| {
                format!(
                    "{}: cannot read {} row file ({e}); refusing to derive a shortened {}",
                    path.display(),
                    roster.row_module,
                    roster.roster_module
                )
            })
        })? {
            super::demand_acquire::RowAcquisition::Read(content) => {
                // Recorded with the bytes this route consumed, after the read: a row file is opened once,
                // and its digest is taken from what is in hand rather than from a second read of disk.
                super::demand_acquire::read_set_record_consumed(
                    &super::module_index_path_key(&path),
                    &content,
                );
                content
            }
            super::demand_acquire::RowAcquisition::AlreadyAcquired(content) => {
                // The fact still enters this frame -- the roster derived here is built from these bytes
                // and must account for its source -- without raising a second acquisition.
                super::demand_acquire::read_set_record_already_acquired(
                    &super::module_index_path_key(&path),
                    &content,
                );
                content
            }
        };
        if matches!(
            admit_row_file(&path.to_string_lossy(), &content, stem, roster)?,
            RowAdmission::Member
        ) {
            names.push(stem.to_string());
        }
        out.push(AcquiredDag {
            path,
            content: Some(content),
            derived: false,
        });
    }
    names.sort();
    out.push(AcquiredDag {
        path: dir.join(ROSTER_BASENAME),
        content: Some(render_roster(roster, &names)),
        derived: true,
    });
    Ok(out)
}

pub fn render_roster(roster: &DerivedRowRoster, names: &[String]) -> String {
    let DerivedRowRoster {
        row_module,
        row_type,
        roster_module,
        roster_declaration,
        ..
    } = roster;
    let mut out = format!(
        "module {roster_module}\n\
         \n\
         import std.types {{ List }}\n\
         import {row_module} {{ {row_type} }}\n"
    );
    for name in names {
        out.push_str(&format!("import {row_module}.{name} {{ {name} }}\n"));
    }
    out.push_str(&format!(
        "\ndata {roster_declaration}: List<{row_type}> = [\n"
    ));
    for name in names {
        out.push_str("  ");
        out.push_str(name);
        out.push_str(",\n");
    }
    out.push_str("]\n");
    out
}

#[cfg(test)]
mod tests {
    use super::{DERIVED_ROW_ROSTERS, RECURRING_FAILURE_MODE, RUNG_DROP};

    /// A base-tree reader over an in-memory listing; an unlisted path is a read fault.
    fn reader<'a>(files: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Result<String, String> + 'a {
        move |rel| {
            files
                .iter()
                .find(|(p, _)| *p == rel)
                .map(|(_, c)| c.to_string())
                .ok_or_else(|| format!("no such file {rel}"))
        }
    }

    #[test]
    fn the_roster_module_is_the_row_module_plus_the_roster_stem() {
        // THE COMPOSITION THE CONST CANNOT EXPRESS, asserted per ledger, so renaming either part
        // reds here rather than silently handing the row join a name it will fail to resolve.
        for roster in DERIVED_ROW_ROSTERS {
            assert_eq!(
                roster.roster_module,
                format!(
                    "{}.{}",
                    roster.row_module,
                    super::ROSTER_BASENAME.trim_end_matches(".dag")
                ),
                "the derived roster's module is its row module plus the roster file's stem"
            );
        }
    }

    #[test]
    fn absent_is_not_an_empty_list_render_of_no_names_is_a_present_empty_literal() {
        let body = super::render_roster(&RECURRING_FAILURE_MODE, &[]);
        assert!(
            // THE LITERAL IS THE POINT: an oracle built from the table would assert
            // `render_roster` against the same const it renders from -- `measure() == measure()`
            // (gunbc.design_argument::fail_closed). These spellings are INDEPENDENT referents.
            body.contains("module gunbc.recurring_failure_mode.roster"),
            "absence of members is a present module with an empty list, not a missing module"
        );
        assert!(body.contains("= [\n]\n"));
        let body = super::render_roster(&RUNG_DROP, &[]);
        assert!(body.contains("module gunbc.rung_drop.roster"));
        assert!(body.contains("data rung_drop_roster: List<RungDrop> = [\n]\n"));
    }

    #[test]
    fn a_base_tree_with_no_row_files_has_no_roster_module_rather_than_an_empty_one() {
        // The two absences are different states with different remedies: a base that never
        // carried the row directory has NO roster module, while a present `= []` asserts the
        // directory exists and is empty. Fabricating the second from the first would give every
        // name in the head roster a base side to be compared against.
        assert_eq!(
            super::roster_from_path_listing(
                "dag/gunbc/recurring_failure_mode/roster.dag",
                ["dag/gunbc/other/thing.dag"],
                reader(&[]),
            ),
            Ok(None)
        );
    }

    #[test]
    fn the_base_side_is_the_base_listing_not_the_head_directory() {
        let files = [
            (
                "dag/gunbc/recurring_failure_mode/beta.dag",
                "module x\nimport gunbc.recurring_failure_mode { RecurringFailureMode }\n\ndata beta: RecurringFailureMode = RecurringFailureMode {\n}\n",
            ),
            (
                "dag/gunbc/recurring_failure_mode/alpha.dag",
                "module x\nimport gunbc.recurring_failure_mode { RecurringFailureMode }\n\ndata alpha: RecurringFailureMode = RecurringFailureMode {\n}\n",
            ),
        ];
        let body = super::roster_from_path_listing(
            "dag/gunbc/recurring_failure_mode/roster.dag",
            [
                "dag/gunbc/recurring_failure_mode/beta.dag",
                "dag/gunbc/recurring_failure_mode/alpha.dag",
                "dag/gunbc/recurring_failure_mode/roster.dag",
                "dag/gunbc/recurring_failure_mode/nested/deep.dag",
                "dag/gunbc/recurring_failure_mode/notes.md",
            ],
            reader(&files),
        )
        .expect("every listed row file is readable")
        .expect("two row files at the base are a present roster");
        assert!(body.contains("import gunbc.recurring_failure_mode.alpha { alpha }"));
        assert!(body.contains("= [\n  alpha,\n  beta,\n]\n"));
        // The roster never rosters itself, and membership is the directory, not its subtrees.
        assert!(!body.contains("roster,"));
        assert!(!body.contains("deep"));
    }

    #[test]
    fn membership_is_selected_by_declared_row_type_not_by_directory() {
        // THE CONTROL PAIR the rung-drop cutover exists for: a new drop file with no roster edit
        // is a member, and a helper module in the same directory is not.
        let files = [
            (
                "dag/gunbc/rung_drop/new_drop.dag",
                "module gunbc.rung_drop.new_drop\nimport gunbc.rung_drop { RungDrop }\n\ndata new_drop: RungDrop = RungDrop {\n}\n",
            ),
            (
                "dag/gunbc/rung_drop/shared_capability.dag",
                "module gunbc.rung_drop.shared_capability\n\ndata shared_capabilities: List<SharedCapability> = []\n",
            ),
        ];
        let body = super::roster_from_path_listing(
            "dag/gunbc/rung_drop/roster.dag",
            files.iter().map(|(p, _)| *p),
            reader(&files),
        )
        .expect("readable")
        .expect("one row file is a present roster");
        assert!(body.contains("import gunbc.rung_drop.new_drop { new_drop }"));
        assert!(body.contains("data rung_drop_roster: List<RungDrop> = [\n  new_drop,\n]\n"));
        assert!(!body.contains("shared_capability"));
    }

    #[test]
    fn an_unreadable_base_row_refuses_rather_than_shortening_the_roster() {
        assert!(super::roster_from_path_listing(
            "dag/gunbc/rung_drop/roster.dag",
            ["dag/gunbc/rung_drop/a.dag"],
            reader(&[]),
        )
        .is_err());
    }

    #[test]
    fn a_derived_roster_path_is_recognised_under_any_sweep_root() {
        for (roster, row) in [
            (
                "dag/gunbc/recurring_failure_mode/roster.dag",
                "dag/gunbc/recurring_failure_mode/some_row.dag",
            ),
            (
                "dag/gunbc/rung_drop/roster.dag",
                "dag/gunbc/rung_drop/some_row.dag",
            ),
            (
                "dag/gunbc/guarantee_stall/roster.dag",
                "dag/gunbc/guarantee_stall/some_row.dag",
            ),
        ] {
            assert!(super::is_derived_roster_path(roster));
            assert_eq!(super::roster_root_prefix(roster), Some("dag"));
            assert!(!super::is_derived_roster_path(row));
            assert_eq!(super::roster_root_prefix(row), None);
        }
    }

    #[test]
    fn row_dir_is_the_modeled_module_home_not_a_bare_folder_name() {
        use std::path::Path;
        assert!(super::row_dir_roster(Path::new("dag/gunbc/recurring_failure_mode")).is_some());
        assert!(super::row_dir_roster(Path::new("gunbc/rung_drop")).is_some());
        assert!(super::row_dir_roster(Path::new("recurring_failure_mode")).is_none());
        assert!(super::row_dir_roster(Path::new("rung_drop")).is_none());
        for roster in DERIVED_ROW_ROSTERS {
            assert_eq!(
                roster.row_dir_rel,
                roster.row_module.replace('.', "/"),
                "directory match is the module path, not a second spelling"
            );
        }
    }

    // ---- In-memory acquisition (`acquire_dir_files`) and its real consumer, the parse sweep. ----

    fn scratch_workspace(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-derived-roster-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("dag/gunbc/rung_drop")).unwrap();
        dir
    }

    fn author(ws: &std::path::Path, rel: &str, body: &str) {
        let path = ws.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    fn drop_row(stem: &str) -> String {
        format!(
            "module gunbc.rung_drop.{stem}\nimport gunbc.rung_drop {{ RungDrop }}\n\ndata {stem}: RungDrop = RungDrop {{ name: \"{stem}\" }}\n"
        )
    }

    /// Every file under `root`, so "nothing was written" is a statement about the tree, not about
    /// one expected path.
    fn tree(root: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path.clone());
                }
                out.push(path);
            }
        }
        out.sort();
        out
    }

    fn rung_drop_fixture(tag: &str) -> std::path::PathBuf {
        let ws = scratch_workspace(tag);
        author(&ws, "dag/gunbc/rung_drop/beta.dag", &drop_row("beta"));
        author(&ws, "dag/gunbc/rung_drop/alpha.dag", &drop_row("alpha"));
        author(
            &ws,
            "dag/gunbc/rung_drop/standing.dag",
            "module gunbc.rung_drop.standing\n\ndata standing_note: Int = 1\n",
        );
        ws
    }

    fn acquire_rung_drop_dir(ws: &std::path::Path) -> Result<Vec<super::AcquiredDag>, String> {
        let mut files = Vec::new();
        crate::cli_run::collect_dag_files_result(&ws.join("dag"), &mut files)?;
        Ok(files)
    }

    fn derived_roster_body(files: &[super::AcquiredDag]) -> String {
        let derived: Vec<_> = files.iter().filter(|f| f.is_derived()).collect();
        assert_eq!(
            derived.len(),
            1,
            "exactly one derived module per row directory"
        );
        derived[0].read().expect("derived content is in memory")
    }

    #[test]
    fn acquisition_contributes_the_roster_in_memory_and_writes_nothing() {
        let ws = rung_drop_fixture("contributes");
        let before = tree(&ws);
        let files = acquire_rung_drop_dir(&ws).expect("acquire");
        let body = derived_roster_body(&files);
        assert!(body.contains("data rung_drop_roster: List<RungDrop> = [\n  alpha,\n  beta,\n]\n"));
        assert!(
            !body.contains("standing"),
            "a helper module is never a member"
        );
        let roster = files.iter().find(|f| f.is_derived()).unwrap();
        assert_eq!(roster.path(), ws.join("dag/gunbc/rung_drop/roster.dag"));
        assert!(!roster.path().exists(), "the derived module has no file");
        // A second invocation sees, and leaves, the identical tree.
        let again = acquire_rung_drop_dir(&ws).expect("acquire again");
        assert_eq!(derived_roster_body(&again), body);
        assert_eq!(
            tree(&ws),
            before,
            "acquisition never writes under a source root"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn adding_and_removing_a_row_file_changes_the_roster() {
        let ws = rung_drop_fixture("membership");
        author(&ws, "dag/gunbc/rung_drop/gamma.dag", &drop_row("gamma"));
        let body = derived_roster_body(&acquire_rung_drop_dir(&ws).unwrap());
        assert!(body.contains("  alpha,\n  beta,\n  gamma,\n]"));
        std::fs::remove_file(ws.join("dag/gunbc/rung_drop/alpha.dag")).unwrap();
        let body = derived_roster_body(&acquire_rung_drop_dir(&ws).unwrap());
        assert!(body.contains("= [\n  beta,\n  gamma,\n]"));
        assert!(!body.contains("alpha"));
        let _ = std::fs::remove_dir_all(&ws);
    }

    fn rfm_scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-derived-roster-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("dag/gunbc/recurring_failure_mode")).unwrap();
        dir
    }

    fn gs_scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-derived-roster-{tag}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0)
        ));
        std::fs::create_dir_all(dir.join("dag/gunbc/guarantee_stall")).unwrap();
        dir
    }

    fn rfm_bare_row(stem: &str) -> String {
        format!(
            "module gunbc.recurring_failure_mode.{stem}\n\
             import gunbc.recurring_failure_mode {{ RecurringFailureMode }}\n\n\
             data {stem}: RecurringFailureMode = RecurringFailureMode {{ identity: \"{stem}\" }}\n"
        )
    }

    fn acquire_rfm_dir(ws: &std::path::Path) -> Result<Vec<super::AcquiredDag>, String> {
        let mut files = Vec::new();
        crate::cli_run::collect_dag_files_result(&ws.join("dag"), &mut files)?;
        Ok(files)
    }

    #[test]
    fn a_rows_only_ledger_builds_its_roster_from_bare_and_full_path_rows() {
        let ws = rfm_scratch("rows_only_green");
        author(
            &ws,
            "dag/gunbc/recurring_failure_mode/bare_case.dag",
            &rfm_bare_row("bare_case"),
        );
        author(
            &ws,
            "dag/gunbc/recurring_failure_mode/full_path_case.dag",
            "module gunbc.recurring_failure_mode.full_path_case\n\
             import gunbc.recurring_failure_mode { RecurringFailureMode }\n\n\
             data full_path_case: gunbc.recurring_failure_mode.RecurringFailureMode = RecurringFailureMode { identity: \"full_path_case\" }\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("bare_case,") && body.contains("full_path_case,"),
            "both the bare head bound through the file's import and the full-path head select the ledger: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_rows_only_ledger_refuses_a_file_that_declares_no_row() {
        let ws = rfm_scratch("rows_only_refuse");
        author(
            &ws,
            "dag/gunbc/recurring_failure_mode/real_row.dag",
            &rfm_bare_row("real_row"),
        );
        author(
            &ws,
            "dag/gunbc/recurring_failure_mode/stray_helper.dag",
            "module gunbc.recurring_failure_mode.stray_helper\n\
             import std.types { Int }\n\
             fn helper(x: Int) -> Int { x }\n",
        );
        let err =
            acquire_rfm_dir(&ws).expect_err("a rows-only ledger must refuse an unaccounted file");
        assert!(
            err.contains("stray_helper.dag") && err.contains("row files only"),
            "the refusal names the file and the ledger rule: {err}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_ledger_with_helpers_never_refuses_a_non_row_file() {
        let ws = gs_scratch("helpers_ok");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/real_stall.dag",
            "module gunbc.guarantee_stall.real_stall\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data real_stall: GuaranteeStall = GuaranteeStall {{ subject: \"s\" }}\n",
        );
        author(
            &ws,
            "dag/gunbc/guarantee_stall/roster_pins.dag",
            "module gunbc.guarantee_stall.roster_pins\n\
             import std.types { List }\nimport gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data restored_stalls: List<GuaranteeStall> = []\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("real_stall,") && !body.contains("restored_stalls"),
            "the helper list is skipped, not refused, in a non-rows-only ledger: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_bare_head_bound_from_a_foreign_module_selects_no_ledger() {
        let ws = gs_scratch("foreign_bound_bare_head");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/legit_stall.dag",
            "module gunbc.guarantee_stall.legit_stall\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data legit_stall: GuaranteeStall = GuaranteeStall {{ subject: \"s\" }}\n",
        );
        // The manager's counterexample: the ledger is imported but only for another name, and the
        // bare head is bound from a foreign module. A module-presence test wrongly enrolls this;
        // selection by the ledger's own import line does not. Positive control is the legit row.
        author(
            &ws,
            "dag/gunbc/guarantee_stall/foreign_twin.dag",
            "module gunbc.guarantee_stall.foreign_twin\n\
             import gunbc.guarantee_stall { NextRungTrigger }\n\
             import foreign.ledger { GuaranteeStall }\n\n\
             data foreign_twin: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("legit_stall,") && !body.contains("foreign_twin"),
            "a bare head selected from the ledger enrolls; the same name bound from a foreign module does not: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_bare_head_shadowed_by_a_local_declaration_selects_no_ledger() {
        let ws = gs_scratch("shadowed_bare_head");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/legit_stall.dag",
            "module gunbc.guarantee_stall.legit_stall\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data legit_stall: GuaranteeStall = GuaranteeStall {{ subject: \"s\" }}\n",
        );
        // The ledger is imported whole, but the file declares its OWN top-level GuaranteeStall, so
        // the bare head denotes the local type, not the ledger's row. module_declared catches it.
        author(
            &ws,
            "dag/gunbc/guarantee_stall/shadowed_stall.dag",
            "module gunbc.guarantee_stall.shadowed_stall\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data GuaranteeStall: GuaranteeStall = GuaranteeStall {{ subject: \"s\" }}\n\
             data shadowed_stall: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("legit_stall,") && !body.contains("shadowed_stall"),
            "a local top-level declaration of the row type shadows the bare head, so that file does not enroll: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_later_foreign_import_of_the_head_wins_and_the_file_does_not_enroll() {
        let ws = gs_scratch("later_foreign_wins");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/foreign_last.dag",
            "module gunbc.guarantee_stall.foreign_last\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\
             import foreign.ledger { GuaranteeStall }\n\n\
             data foreign_last: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            !body.contains("foreign_last,"),
            "the LATER of two direct imports of the same name wins by the compiler's import-order precedence, so the bare head is foreign-bound and this file does not enroll: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_later_ledger_import_of_the_head_wins_and_the_file_enrolls() {
        let ws = gs_scratch("later_ledger_wins");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/ledger_last.dag",
            "module gunbc.guarantee_stall.ledger_last\n\
             import foreign.ledger { GuaranteeStall }\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data ledger_last: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("ledger_last,"),
            "the same two imports in the opposite order put the LEDGER last, so the bare head is ledger-bound and the file enrolls: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_type_parameter_named_like_the_row_type_does_not_shadow_a_sibling_row() {
        let ws = gs_scratch("type_param_no_shadow");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/tp_row.dag",
            "module gunbc.guarantee_stall.tp_row\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data tp_row: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n\
             fn identity<GuaranteeStall>(x: GuaranteeStall) -> GuaranteeStall { x }\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("tp_row,"),
            "a type parameter named GuaranteeStall on an unrelated fn is bound only inside that fn, is not a top-level declaration, so it does not shadow the sibling row's ledger-bound bare head: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_ledger_whole_module_import_binds_the_bare_head_and_the_file_enrolls() {
        let ws = gs_scratch("ledger_wildcard_enrolls");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/ledger_wild.dag",
            "module gunbc.guarantee_stall.ledger_wild\n\
             import gunbc.guarantee_stall\n\n\
             data ledger_wild: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("ledger_wild,"),
            "importing the ledger whole makes the bare head denote the ledger's own row type, so the file enrolls: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_foreign_whole_module_import_beside_a_bare_head_refuses_rather_than_guess() {
        let ws = gs_scratch("foreign_wildcard_refuses");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/foreign_wild.dag",
            "module gunbc.guarantee_stall.foreign_wild\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\
             import foreign.ledger\n\n\
             data foreign_wild: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let err = acquire_rfm_dir(&ws)
            .expect_err("a foreign whole-module import beside a bare head refuses, not guesses");
        assert!(
            err.contains("foreign_wild.dag"),
            "the refusal is located by the file: {err}"
        );
        assert!(
            err.contains("foreign.ledger"),
            "the refusal names the whole-module import whose export surface is unobservable: {err}"
        );
        assert!(
            err.contains("export surface"),
            "the refusal states the cause: {err}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_foreign_whole_module_import_before_a_braced_ledger_import_enrolls() {
        let ws = gs_scratch("foreign_wildcard_before_ledger_enrolls");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/wild_then_ledger.dag",
            "module gunbc.guarantee_stall.wild_then_ledger\n\
             import gunbc.guarantee_rung\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\n\
             data wild_then_ledger: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("wild_then_ledger,"),
            "a foreign whole-module import that is superseded by a LATER braced ledger import is not the winning position, so the head stays ledger-bound and the file enrolls rather than refusing: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_foreign_braced_import_not_naming_the_head_leaves_the_ledger_bound_and_enrolls() {
        let ws = gs_scratch("foreign_braced_other_enrolls");
        author(
            &ws,
            "dag/gunbc/guarantee_stall/braced_other.dag",
            "module gunbc.guarantee_stall.braced_other\n\
             import gunbc.guarantee_stall { GuaranteeStall }\n\
             import gunbc.guarantee_rung { Mitigatable }\n\n\
             data braced_other: GuaranteeStall = GuaranteeStall {{ subject: \"t\" }}\n",
        );
        let body = derived_roster_body(&acquire_rfm_dir(&ws).unwrap());
        assert!(
            body.contains("braced_other,"),
            "a foreign braced import that does not name the row type is not a candidate binding, so the bare head stays ledger-bound and the file enrolls: {body}"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn a_legacy_physical_roster_refuses_located_and_is_neither_consumed_nor_deleted() {
        let ws = rung_drop_fixture("legacy");
        let legacy = ws.join("dag/gunbc/rung_drop/roster.dag");
        std::fs::write(&legacy, "module gunbc.rung_drop.roster\n\nSTALE\n").unwrap();
        let err = acquire_rung_drop_dir(&ws).expect_err("a physical roster must refuse");
        assert!(
            err.contains(&legacy.display().to_string()),
            "located: {err}"
        );
        assert!(
            err.contains("gunbc.rung_drop.roster"),
            "names the identity: {err}"
        );
        assert_eq!(
            std::fs::read_to_string(&legacy).unwrap(),
            "module gunbc.rung_drop.roster\n\nSTALE\n",
            "the loader performs no cleanup"
        );
        // The tolerant walk refuses identically rather than swallowing it.
        let mut files = Vec::new();
        assert!(crate::cli_run::collect_dag_files_tolerant(&ws.join("dag"), &mut files).is_err());
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[test]
    fn an_unreadable_row_input_refuses_rather_than_shortening_the_roster() {
        let ws = rung_drop_fixture("unreadable");
        let dir = ws.join("dag/gunbc/rung_drop");
        // A listed row input whose bytes cannot be read (here: listed, then gone before the read).
        let bad = dir.join("broken.dag");
        let err = super::acquire_dir_files(
            &dir,
            vec![dir.join("alpha.dag"), bad.clone(), dir.join("beta.dag")],
        )
        .err();
        let err = err.expect("an unreadable listed row refuses");
        assert!(err.contains(&bad.display().to_string()), "located: {err}");
        let _ = std::fs::remove_dir_all(&ws);
    }

    #[cfg(unix)]
    #[test]
    fn acquisition_works_over_read_only_source_roots() {
        use std::os::unix::fs::PermissionsExt;
        let ws = rung_drop_fixture("readonly");
        let dir = ws.join("dag/gunbc/rung_drop");
        let set = |mode: u32| {
            for d in [ws.join("dag"), ws.join("dag/gunbc"), dir.clone()] {
                std::fs::set_permissions(&d, std::fs::Permissions::from_mode(mode)).unwrap();
            }
        };
        set(0o555);
        let result = acquire_rung_drop_dir(&ws);
        set(0o755);
        let body = derived_roster_body(&result.expect("read-only roots acquire"));
        assert!(body.contains("  alpha,\n  beta,\n]"));
        assert!(!dir.join("roster.dag").exists());
        let _ = std::fs::remove_dir_all(&ws);
    }

    /// THE PRODUCER -> CONSUMER WITNESS: the required-CI parse sweep, over unchanged source roots,
    /// indexes the derived roster module from the in-memory contribution and leaves the tree as
    /// it found it.
    #[test]
    fn the_parse_sweep_indexes_the_derived_roster_without_writing_it() {
        let ws = rung_drop_fixture("sweep");
        let before = tree(&ws);
        let sweep = crate::cli_run::run_dag_parse_sweep(&ws, &["dag"]).expect("sweep parses");
        let record =
            crate::cli_run::declaration_index::index_get(&sweep.index, "gunbc.rung_drop.roster")
                .expect("the derived roster module is in the sweep index");
        assert_eq!(record.rel_path, "dag/gunbc/rung_drop/roster.dag");
        assert!(record.declared.contains("rung_drop_roster"));
        assert!(crate::cli_run::declaration_index::index_get(
            &sweep.index,
            "gunbc.rung_drop.standing"
        )
        .is_some());
        assert_eq!(
            tree(&ws),
            before,
            "the sweep writes nothing under its roots"
        );
        let _ = std::fs::remove_dir_all(&ws);
    }
}
