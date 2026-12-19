//! Read revision sources and parse environments for the joint claim join and revision tests.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::cli_run::declaration_index::{record_from_module, ModuleDeclarationRecord};
use crate::cli_run::DAG_PARSE_SWEEP_ROOTS;

// ---------------------------------------------------------------------------
// ACQUISITION — git over the workspace, and the two sides of one diff
// ---------------------------------------------------------------------------

/// Run one `git` invocation in `workspace` to completion and return its stdout, or refuse with
/// what it said. The one shell-out shape every baseline question here shares.
pub fn git_stdout(workspace: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("git")
        .args(args)
        .current_dir(workspace)
        .env("GIT_PAGER", "cat")
        .output()
        .map_err(|e| format!("spawn git {}: {e}", args.join(" ")))?;
    if !out.status.success() {
        return Err(format!(
            "git {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim_end().to_string())
}

/// Whether a repository path is one the head sweep would have parsed. The two exclusions mirror
/// `run_dag_parse_sweep`'s: build output, and the parser's deliberately malformed fixtures. A
/// base file the head sweep would not read must not enter the base index, or the two sides are
/// measured by different instruments.
///
/// THIS ANSWERS THE PARSER'S QUESTION AND NOTHING ELSE, AND IT IS APPLIED AT THE POINT OF USE.
/// It used to be applied inside `diff_sides`, so the only available answer to "what did this
/// change touch" was already narrowed to `.dag` — and a second consumer asking a DIFFERENT
/// question read that narrowed list as if it were the diff. That consumer asked about a `.rs`
/// path, a `.rs` path cannot survive a `.dag` filter, and the arm it fed was therefore false on
/// every production run: an upstream filter written for one question silently deciding another,
/// with nothing joining them (`gunbc.recurring_failure_mode` `incidental_denominator_as_wall`).
/// The repair is not a second path list — that would be two representations of one fact, the same
/// class one step later. `diff_sides` reports what the diff touched, once; every consumer applies
/// the scope its own question needs, here.
pub fn in_sweep_scope(rel: &str) -> bool {
    rel.ends_with(".dag")
        && DAG_PARSE_SWEEP_ROOTS
            .iter()
            .any(|root| rel.starts_with(&format!("{root}/")))
        && !rel.contains("/target/")
        && !rel.contains("/tests/fixtures/")
}

/// The two sides of a diff, at file grain: which head paths the change touched, and which base
/// paths must be re-read to reconstruct the baseline.
///
/// THEY ARE NOT THE SAME SET, AND A RENAME IS WHERE THEY COME APART. `git diff --name-only`
/// reports a detected rename as ONE path -- the destination (rename detection is on by default).
/// An earlier revision read that list as both sides, so a renamed module lost its base side: the
/// source was never re-read and the destination is absent from the base tree, so every
/// declaration read as newly added. Review 56471 was right to reject it.
///
/// So the diff is read rename-aware, `--name-status -z -M`, each entry contributing to the sides
/// SEPARATELY: a rename gives its destination to head and its source to base, an addition only a
/// head path, a deletion only a base path, a modification the same path to both.
///
/// THE SIDES ARE UNFILTERED, WHICH IS WHAT MAKES THIS ONE AUTHORITY FOR WHAT THE DIFF TOUCHED.
/// Scope is not applied here: it belongs to the QUESTION being asked, not to the diff — the
/// baseline reconstruction wants the parser's `in_sweep_scope`, and a rename may still cross a
/// scope boundary either way, so the scope is applied PER SIDE at the call site.
pub fn diff_sides(name_status_z: &str) -> (Vec<String>, Vec<String>) {
    let mut head_touched = Vec::new();
    let mut base_side = Vec::new();
    let mut fields = name_status_z.split('\0').filter(|f| !f.is_empty());
    while let Some(status) = fields.next() {
        // A rename or copy carries a similarity score after the letter and TWO paths after that.
        let renamed = status.starts_with('R') || status.starts_with('C');
        let Some(first) = fields.next() else { break };
        if renamed {
            let Some(second) = fields.next() else { break };
            base_side.push(first.to_string());
            head_touched.push(second.to_string());
        } else if status.starts_with('A') {
            head_touched.push(first.to_string());
        } else if status.starts_with('D') {
            base_side.push(first.to_string());
        } else {
            base_side.push(first.to_string());
            head_touched.push(first.to_string());
        }
    }
    (head_touched, base_side)
}

/// One base-side source parsed into records, or a refusal naming what could not be read.
///
/// A BASE FILE THAT DOES NOT PARSE IS AN UNOBSERVABLE BASELINE, NOT AN EMPTY ONE, and the
/// difference decides the verdict of whatever compares against it. An earlier revision returned
/// an empty vec as "the conservative direction" because it only made the caller quieter.
/// Backwards, and review 56449 was right to reject it: rows with no base side are not deltas,
/// so every row that file carried silently STOPS BEING COMPARED while the caller answers
/// success — the empty-observation narrow, ⊥-as-answer conflated with ⊥-as-ignorance, strictly
/// worse than the widen gunbc.design_argument::fail_closed forbids: a widen is expensive, a narrow is silently uncovered.
///
/// The head sweep refuses on diagnostics, so refusing here keeps both sides on ONE instrument.
/// History is not this module's to repair — but "I cannot see the baseline" is a refusal to
/// state, not a fact to assume.
///
/// Annotation binding cannot refuse (std.source_annotation attaches every comment to its gap), so
/// the annotation-grain exception `fail_closed_gate_refuses_its_own_repair` once needed has no
/// population: any diagnostic, or a file that produced no module, is an unobservable base.
/// THE ENVIRONMENT IS REQUIRED, NOT DEFAULTED. A default would be the HEAD grammar, and this
/// function's entire job is reading the BASE revision -- so a forgetful caller would read base text
/// under head rules and answer confidently, which is
/// `gunbc.recurring_failure_mode.base_readability_gate_refuses_a_grammar_change` itself. A caller
/// that genuinely means the head environment says so at the call site.
pub fn base_records(
    rel: &str,
    content: &str,
    environment: std::rc::Rc<crate::std_syntax::ParseEnvironment>,
) -> Result<Vec<ModuleDeclarationRecord>, String> {
    let fill = crate::v1_compiler_compile::parse_revision_declarations_with_environment(
        std::rc::Rc::new(
            vec![std::rc::Rc::new(crate::v1_compiler_compile::SourceFile {
                path: rel.to_string(),
                content: content.to_string(),
            })]
            .into(),
        ),
        environment,
    );
    if !fill.diagnostics.is_empty() {
        return Err(format!(
            "{rel} does not parse at the base revision ({} diagnostic(s)), so its base-side \
             declarations cannot be read",
            fill.diagnostics.len()
        ));
    }
    let source_indices: std::rc::Rc<
        im::HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>>,
    > = std::rc::Rc::new(
        fill.newline_indices
            .iter()
            .fold(im::HashMap::new(), |acc, i| {
                acc.update(i.file.clone(), i.clone())
            }),
    );
    Ok(fill
        .modules
        .iter()
        .map(|module| record_from_module(module, &source_indices, rel, &fill.occurrence_transport))
        .collect())
}

// THE PARSE ENVIRONMENT OF A REVISION THAT IS NOT THE RUNNING BINARY'S.
//
// `ParseEnvironment` (`std.syntax`) is threaded through the tokenizer and parser so that reading a
// revision's source does not mean reading it under whatever grammar this binary was built with.
// That thread is inert until something can PRODUCE an environment other than the compiled-in
// `dag_parse_environment`. This is that producer, and the revision SELECTS THE SOURCE: the bytes
// evaluated are the bytes git holds at that revision, not the worktree's.
//
// WHY: `gunbc.recurring_failure_mode.base_readability_gate_refuses_a_grammar_change`. A gate that
// compares base-side declarations against head-side ones parses both with one compiler, and has no
// representable arm for "the base is well formed under its OWN grammar and unreadable only under
// the head's" -- so a change that edits the grammar is refused in proportion to how thoroughly it
// succeeded. The joint claim join reads each revision under its own grammar.
//
// ONE MATERIALIZATION, THEN THE REPOSITORY'S OWN INDEX. An earlier revision of this code listed the
// whole `.dag` tree and ran one `git show` per file -- 5,306 subprocesses on every required run --
// and recognized `module` and `import` with its own line-prefix scanner, which is a second grammar
// for declarations the module index already recognizes (section 3). Both are gone: one
// `git archive` writes the revision's `dag/` tree into a caller-owned directory, and the real
// module index and entry resolver read it from there. The loader therefore cannot disagree with the
// compiler about what a module is, because it does not decide.
//
// DECODE IS NOT HAND-WRITTEN. `Value` -> `value_to_wire_json` -> `serde_json::from_value`: the wire
// encoder resolves its tag policy from the same emitter that wrote the `#[serde(...)]` attributes
// on the mirror struct, so encoder and decoder cannot disagree about shape unless the emitter
// disagrees with itself. A hand-written decoder would fork the type's shape across nine types and
// drift the first time a field was added to `SyntaxSpec`.
//
// WHAT IT DOES NOT COVER. This reproduces the DECLARATIVE environment: which words are keywords,
// which item forms exist, which operators bind how. It does NOT reproduce the revision's PARSER --
// body parsers are dispatched on `body_kind` to code compiled into this binary, so a revision whose
// body parser behaved differently is not reproduced by supplying its environment and must not be
// claimed to be. That population stays outside the covered set.

/// The module whose declarations ARE the dag realization's parse environment.
const ENVIRONMENT_MODULE: &str = "extdeps.languages.dag.syntax";
/// The data item within it that carries the environment value.
const ENVIRONMENT_ITEM: &str = "dag_parse_environment";
/// The path, relative to the repository root, of the file declaring `ENVIRONMENT_MODULE`.
const ENVIRONMENT_MODULE_PATH: &str = "dag/extdeps/languages/dag/syntax.dag";

/// The module whose `SyntaxSpec` record the operator-row authority is asked of. The environment
/// module imports it (`dag_syntax_spec` builds `SyntaxSpec { .. }`), so it is in every closure this
/// reader ever evaluates -- its absence is itself a refusal.
const STD_SYNTAX_MODULE: &str = "std.syntax";
/// Where the corpus of `.dag` declarations lives, relative to the repository root.
const DAG_SOURCE_ROOT: &str = "dag";

/// Why an environment could not be produced for a revision.
///
/// EVERY ARM IS A REFUSAL, NEVER A SUBSTITUTION. The tempting arm when a base environment cannot be
/// read is to fall back to the head's -- precisely the assumption this code exists to remove, and it
/// would fail open on exactly the changes that alter the grammar. Section 5's absorbing fallback in
/// its purest form: nothing is missed, so the arm reads as safe, while the only signal that the base
/// was unreadable is destroyed. So the failure is typed and located and the caller decides what an
/// unreadable base means for its own verdict.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnvironmentLoadRefusal {
    /// `git` could not be run, or answered non-zero, while reading this revision.
    RevisionUnreadable {
        revision: String,
        step: String,
        cause: String,
    },
    /// The revision's materialized tree has no file at the environment module's path.
    EnvironmentModuleMissing { revision: String, path: String },
    /// The materialized corpus did not resolve, or the item did not evaluate.
    ClosureNotEvaluable { revision: String, cause: String },
    /// Walking the revision's OWN closure reached an import no file at that revision declares.
    ///
    /// Carried as data -- the missing module and the file that imports it -- because the closure
    /// walk is what found it: no refusal text is parsed to learn which module was absent.
    ClosureMemberMissing {
        revision: String,
        module: String,
        imported_by: String,
    },
    /// `ENVIRONMENT_ITEM` is not declared by `ENVIRONMENT_MODULE` at this revision.
    ///
    /// Separate from `ClosureNotEvaluable` because it is the HOMONYM refusal: the interpreter
    /// resolves a data item by bare name across the whole closure, so without this check a
    /// `dag_parse_environment` declared anywhere else could silently supply the grammar. The
    /// environment must come from the declaration that owns it.
    EnvironmentItemNotOwned {
        revision: String,
        item: String,
        module: String,
    },
    /// The item evaluated, but its value did not decode into the typed environment.
    ///
    /// The arm that fires on emitted-schema drift -- a field the wire encoder omits that the mirror
    /// struct requires. Separate from `ClosureNotEvaluable` because the owners differ: that one is a
    /// defect in the revision being read, this one is THIS binary disagreeing with its own emitter.
    ValueNotDecodable { revision: String, cause: String },
    /// The kernel-name set declared at this revision could not be read as a set of names.
    ///
    /// Separate from the environment arms because the subject differs: this is `std.types`
    /// `kernel_type_set`, not the grammar, and an operator reading the refusal must be told which
    /// fact was unreadable.
    KernelSetNotReadable { revision: String, cause: String },
}

/// The operator-facing text of a refusal.
///
/// A FREE FUNCTION, NOT A `Display` IMPL, because this module's seed-growth roster enumerates every
/// declaration it carries by `DeclarationRef`, and an `impl` block is the one item that roster
/// structurally cannot cite -- the reason an earlier lane converted the module's methods to free
/// functions. An earlier revision of this change added `impl Display` here and left the roster's
/// "carries no impl block" sentence standing over it; this keeps the sentence true.
pub fn environment_load_refusal_text(refusal: &EnvironmentLoadRefusal) -> String {
    match refusal {
        EnvironmentLoadRefusal::RevisionUnreadable {
            revision,
            step,
            cause,
        } => format!("reading revision {revision} failed at {step}: {cause}"),
        EnvironmentLoadRefusal::EnvironmentModuleMissing { revision, path } => format!(
            "{path} does not exist at revision {revision}, so the value it declares cannot be \
                 read"
        ),
        EnvironmentLoadRefusal::ClosureNotEvaluable { revision, cause } => {
            format!("the declaring closure at revision {revision} did not evaluate: {cause}")
        }
        EnvironmentLoadRefusal::EnvironmentItemNotOwned {
            revision,
            item,
            module,
        } => format!(
            "`{item}` is not declared by `{module}` at revision {revision}, so the value a \
                 bare-name lookup would return is not that declaration's"
        ),
        EnvironmentLoadRefusal::ValueNotDecodable { revision, cause } => format!(
            "the parse environment at revision {revision} evaluated but did not decode into \
                 this binary's `ParseEnvironment`: {cause}"
        ),
        EnvironmentLoadRefusal::KernelSetNotReadable { revision, cause } => format!(
            "the kernel-name set declared at revision {revision} could not be read: {cause}"
        ),
        EnvironmentLoadRefusal::ClosureMemberMissing {
            revision,
            module,
            imported_by,
        } => format!(
            "{imported_by} imports {module} at revision {revision}, and no file at that revision \
             declares it, so the revision's own closure cannot be formed"
        ),
    }
}

/// Run one `git` invocation to completion, or refuse with what it said.
fn git_capture(
    repo: &std::path::Path,
    revision: &str,
    step: &str,
    args: &[&str],
) -> Result<Vec<u8>, EnvironmentLoadRefusal> {
    let out = std::process::Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: step.to_string(),
            cause: format!("git failed to start: {e}"),
        })?;
    if !out.status.success() {
        return Err(EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: step.to_string(),
            cause: String::from_utf8_lossy(&out.stderr).trim().to_string(),
        });
    }
    Ok(out.stdout)
}

/// The object id git holds for one path at one revision, or `None` if the path is absent.
///
/// Used to decide whether two revisions share a parse environment WITHOUT materializing either:
/// object identity is content identity, so equal ids over the environment's declaring files mean the
/// environments are equal by construction rather than by comparison.
pub fn blob_id_at(
    repo: &std::path::Path,
    revision: &str,
    path: &str,
) -> Result<Option<String>, EnvironmentLoadRefusal> {
    let spec = format!("{revision}:{path}");
    let out = std::process::Command::new("git")
        .args(["rev-parse", "--verify", "--quiet", &spec])
        .current_dir(repo)
        .output()
        .map_err(|e| EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: format!("rev-parse {spec}"),
            cause: format!("git failed to start: {e}"),
        })?;
    if !out.status.success() {
        return Ok(None);
    }
    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if id.is_empty() {
        Ok(None)
    } else {
        Ok(Some(id))
    }
}

/// Materialize under `dest` the closure of `entry_rel` AS THE REVISION ITSELF DECLARES IT.
///
/// THE CLOSURE IS A FACT ABOUT THE REVISION, so it is read from the revision. An earlier shape took
/// the closure from the LIVE (head) tree and archived those paths at the base: a head that added a
/// member to the closure asked the base for a file the base never had and refused at `git archive`
/// (gunbc#13378's floor: `pathspec 'dag/std/unicode/scalar.dag' did not match`), and a base whose
/// closure had a member the head dropped was materialized incomplete. Neither is the base's closure.
///
/// ONLY THE CLOSURE IS SHOWN TO THE INDEX, NEVER THE WHOLE TREE, and the reason is the class this
/// loader exists to repair, met one level down. The module index that resolves the environment parses
/// every `.dag` file it is shown with THIS binary's grammar. Materializing the whole `dag/` tree for
/// the index therefore parsed every base-side file under the head's grammar in order to learn the
/// base's grammar -- and a base file written in the base's grammar refused inside the loader before
/// the environment was ever evaluated. The grammar-differs witness caught exactly that.
///
/// COST, STATED: the scan extracts the revision's whole `dag/` tree in one `git archive`, because a
/// module's declaring file is known only from the files' own headers. This route runs only when the
/// two revisions' environments differ (or the kernel-name file differs), never on the ordinary pull
/// request, which `environment_agreement` settles by object identity first.
///
/// THE HONEST BOUNDARY THIS DRAWS: the loader can read a base whose grammar differs from the head's
/// so long as the base's ENVIRONMENT CLOSURE is itself readable under the head's grammar. A change
/// that alters the grammar AND uses the altered grammar inside `std.syntax`'s own closure is outside
/// any head-built loader's reach -- the same bootstrap boundary the compiler itself has -- and it
/// refuses as `ClosureNotEvaluable`, never answering under the wrong rules. `dest` is the caller's
/// to remove.
fn materialize_revision_closure_at(
    repo: &std::path::Path,
    revision: &str,
    entry_rel: &str,
    dest: &std::path::Path,
) -> Result<(), EnvironmentLoadRefusal> {
    let scan = revision_scratch_root("closure-scan");
    let outcome = materialize_revision_paths(repo, revision, &scan, &[DAG_SOURCE_ROOT])
        .and_then(|()| revision_closure_paths_in(&scan, revision, entry_rel))
        .and_then(|closure| {
            for rel in &closure {
                let to = dest.join(rel);
                if let Some(parent) = to.parent() {
                    std::fs::create_dir_all(parent).map_err(|e| {
                        EnvironmentLoadRefusal::RevisionUnreadable {
                            revision: revision.to_string(),
                            step: "create closure directory".to_string(),
                            cause: format!("{}: {e}", parent.display()),
                        }
                    })?;
                }
                std::fs::copy(scan.join(rel), &to).map_err(|e| {
                    EnvironmentLoadRefusal::RevisionUnreadable {
                        revision: revision.to_string(),
                        step: "copy closure member".to_string(),
                        cause: format!("{rel}: {e}"),
                    }
                })?;
            }
            Ok(())
        });
    let _ = std::fs::remove_dir_all(&scan);
    outcome?;
    if !dest.join(entry_rel).exists() {
        return Err(EnvironmentLoadRefusal::EnvironmentModuleMissing {
            revision: revision.to_string(),
            path: entry_rel.to_string(),
        });
    }
    Ok(())
}

pub fn revision_closure_paths(
    repo: &std::path::Path,
    revision: &str,
    entry_rel: &str,
) -> Result<BTreeSet<String>, EnvironmentLoadRefusal> {
    let scan = revision_scratch_root("closure-scan");
    let outcome = materialize_revision_paths(repo, revision, &scan, &[DAG_SOURCE_ROOT])
        .and_then(|()| revision_closure_paths_in(&scan, revision, entry_rel));
    let _ = std::fs::remove_dir_all(&scan);
    outcome
}

fn revision_closure_paths_in(
    root: &std::path::Path,
    revision: &str,
    entry_rel: &str,
) -> Result<BTreeSet<String>, EnvironmentLoadRefusal> {
    if !root.join(entry_rel).exists() {
        return Err(EnvironmentLoadRefusal::EnvironmentModuleMissing {
            revision: revision.to_string(),
            path: entry_rel.to_string(),
        });
    }
    let unreadable = |step: &str, cause: String| EnvironmentLoadRefusal::RevisionUnreadable {
        revision: revision.to_string(),
        step: step.to_string(),
        cause,
    };
    let mut declaring: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    let mut pending = vec![root.join(DAG_SOURCE_ROOT)];
    while let Some(dir) = pending.pop() {
        let entries = std::fs::read_dir(&dir)
            .map_err(|e| unreadable("list revision tree", format!("{}: {e}", dir.display())))?;
        for entry in entries {
            let path = entry
                .map_err(|e| unreadable("list revision tree", format!("{}: {e}", dir.display())))?
                .path();
            if path.is_dir() {
                pending.push(path);
                continue;
            }
            if path.extension().map(|e| e != "dag").unwrap_or(true) {
                continue;
            }
            let content = std::fs::read_to_string(&path).map_err(|e| {
                unreadable("read revision file", format!("{}: {e}", path.display()))
            })?;
            let Some(module) = super::extract_module_path(&content) else {
                continue;
            };
            let rel = path
                .strip_prefix(root)
                .map_err(|e| unreadable("relativize revision file", e.to_string()))?
                .to_string_lossy()
                .replace('\\', "/");
            if let Some(prior) = declaring.insert(module.clone(), rel.clone()) {
                return Err(EnvironmentLoadRefusal::ClosureNotEvaluable {
                    revision: revision.to_string(),
                    cause: format!("module {module} is declared by both {prior} and {rel}"),
                });
            }
        }
    }
    let mut closure = BTreeSet::new();
    let mut queue = vec![entry_rel.to_string()];
    while let Some(rel) = queue.pop() {
        if !closure.insert(rel.clone()) {
            continue;
        }
        let content = std::fs::read_to_string(root.join(&rel))
            .map_err(|e| unreadable("read closure member", format!("{rel}: {e}")))?;
        let refused = |cause: String| EnvironmentLoadRefusal::ClosureNotEvaluable {
            revision: revision.to_string(),
            cause: format!("{rel}: {cause}"),
        };
        let (tree, lines) =
            super::entry_resolve::parse_module_node_located(&rel, &content).map_err(&refused)?;
        let refs = super::entry_resolve::parsed_file_references_in_tree(
            &tree.name,
            &mut |name| declaring.contains_key(name),
            &tree,
            &lines,
        )
        .map_err(refused)?;
        let qualified =
            super::qualified_reference_module_paths(&refs, |name| declaring.contains_key(name));
        for module in refs.imports.into_iter().chain(qualified) {
            match declaring.get(&module) {
                Some(member) => queue.push(member.clone()),
                None => {
                    return Err(EnvironmentLoadRefusal::ClosureMemberMissing {
                        revision: revision.to_string(),
                        module,
                        imported_by: rel.clone(),
                    })
                }
            }
        }
    }
    Ok(closure)
}

/// Materialize the named paths of one revision under `dest`: one `git archive`, one `tar -x`.
///
/// THE ONE ACQUISITION ROUTE. Every consumer that needs a revision's bytes on disk -- the
/// environment loader above for its closure, the parse-environment witnesses for a whole `dag/`
/// tree -- comes through here, so acquisition is checked once and a defect in it is found once. An
/// earlier shape had the witnesses carrying their own `sh -c "git archive | tar"` string beside
/// this function: the same pipeline twice over, one of them unchecked hand-shell. A pathspec may
/// name a directory (`dag`) or a file; git archive accepts both.
pub fn materialize_revision_paths(
    repo: &std::path::Path,
    revision: &str,
    dest: &std::path::Path,
    paths: &[&str],
) -> Result<(), EnvironmentLoadRefusal> {
    std::fs::create_dir_all(dest).map_err(|e| EnvironmentLoadRefusal::RevisionUnreadable {
        revision: revision.to_string(),
        step: "create materialization directory".to_string(),
        cause: e.to_string(),
    })?;
    let mut args: Vec<&str> = vec!["archive", "--format=tar", revision];
    args.extend_from_slice(paths);
    let archive = git_capture(repo, revision, "archive", &args)?;
    let tar_path = dest.join("dag-tree.tar");
    std::fs::write(&tar_path, &archive).map_err(|e| {
        EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: "write archive".to_string(),
            cause: e.to_string(),
        }
    })?;
    let extract = std::process::Command::new("tar")
        .arg("-xf")
        .arg(&tar_path)
        .arg("-C")
        .arg(dest)
        .output()
        .map_err(|e| EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: "tar -xf".to_string(),
            cause: format!("tar failed to start: {e}"),
        })?;
    if !extract.status.success() {
        return Err(EnvironmentLoadRefusal::RevisionUnreadable {
            revision: revision.to_string(),
            step: "tar -xf".to_string(),
            cause: String::from_utf8_lossy(&extract.stderr).trim().to_string(),
        });
    }
    let _ = std::fs::remove_file(&tar_path);
    Ok(())
}

/// Decode an evaluated environment value into this binary's `ParseEnvironment`.
///
/// The historical-operator-row migration (see `OperatorRowAuthority`) is decided HERE, from the
/// SAME context that produced the value: the evaluation context is built from the revision's own
/// materialized tree, so asking that context whether the revision's own `std.syntax` declares the
/// rows asks the revision, not the bytes.
pub fn decode_environment_value(
    value: &crate::v1_interpreter::Value,
    ctx: &crate::v1_interpreter::InterpContext,
    revision: &str,
) -> Result<std::rc::Rc<crate::std_syntax::ParseEnvironment>, EnvironmentLoadRefusal> {
    let wire = super::value_to_wire_json(value, ctx).map_err(|e| {
        EnvironmentLoadRefusal::ValueNotDecodable {
            revision: revision.to_string(),
            cause: format!("wire-encode: {e}"),
        }
    })?;
    let authority = operator_row_authority(ctx, revision)?;
    decode_environment_wire(&wire, revision, authority)
}

/// Whether this revision's grammar declared the operator-row fields, decided from the revision's
/// OWN source, never from the shape of the bytes.
///
/// THE AUTHORITY IS THE REVISION, NOT THE WIRE. The evaluation context passed to
/// `decode_environment_value` is built from the revision's materialized tree, so the
/// `SyntaxSpec` record its `std.syntax` module declares is THIS revision's declaration. A decoder
/// that guessed "historical" from a missing key would silently restore the old powers for a
/// CURRENT revision whose encoder lost the field -- the exact silent-wrongness class this PR
/// closes (gunbc.design_argument::fail_closed: no escape hatch; gunbc.design_argument::closed_grounded_substrate: the richer source always exists,
/// here it is the revision's own text, so a heuristic is not merely avoidable, it is unnecessary).
pub enum OperatorRowAuthority {
    /// The revision's own `std.syntax` declares BOTH rows: decode the wire exactly as it is. If a
    /// field is then missing from the bytes, serde refuses with `ValueNotDecodable` -- a loud
    /// disagreement between this binary and its own emitter, never a fill.
    Declared,
    /// The revision's own `std.syntax` declares NEITHER row: this revision predates the
    /// declaration, and its wire legitimately lacks both fields. They are filled with the
    /// `historical_operator_rows`, which reproduce what that revision's own parser read from
    /// literals, so this binary's table-driven parser makes that revision's parse decisions.
    PredatesDeclaration,
}

/// Ask the revision's own tree which side of the declaration commit it is on.
fn operator_row_authority(
    ctx: &crate::v1_interpreter::InterpContext,
    revision: &str,
) -> Result<OperatorRowAuthority, EnvironmentLoadRefusal> {
    let refused = |cause: String| EnvironmentLoadRefusal::ClosureNotEvaluable {
        revision: revision.to_string(),
        cause,
    };
    let module = ctx
        .typed_module_for_authored_path(STD_SYNTAX_MODULE)
        .ok_or_else(|| {
            refused(format!(
                "the environment's own closure declares no `{STD_SYNTAX_MODULE}` module; the \
                 operator-row authority cannot be asked of the revision"
            ))
        })?;
    let syntax_spec = module
        .module
        .children
        .iter()
        // A type declaration carries no body (a function or data row does); the record connective
        // is Conj; the field names are the declaration children's names (the same node-shape facts
        // measured on the parsed module).
        .find(|decl| {
            decl.body.is_none()
                && decl.name == "SyntaxSpec"
                && matches!(decl.connective, crate::v1_std_core::Connective::Conj)
        })
        .ok_or_else(|| {
            refused(format!(
                "`{STD_SYNTAX_MODULE}` declares no record `SyntaxSpec`; the environment could not \
                 have been built from this closure"
            ))
        })?;
    let declared = |field: &str| syntax_spec.children.iter().any(|f| f.name == field);
    match (declared("prefix_operators"), declared("postfix_operators")) {
        (true, true) => Ok(OperatorRowAuthority::Declared),
        (false, false) => Ok(OperatorRowAuthority::PredatesDeclaration),
        // One row declared and the other not is not any revision this repository ever had: the
        // declaration commit added both fields together. Reading such a tree as either side would
        // be a guess, so refuse and name the disagreement.
        (prefix, postfix) => Err(refused(format!(
            "`{STD_SYNTAX_MODULE}` declares SyntaxSpec with prefix_operators={prefix} but \
             postfix_operators={postfix}; the rows were declared together by one commit, so a \
             tree declaring exactly one is a defect, not a revision"
        ))),
    }
}

/// The binding powers the seed parser used as LITERALS before the operator rows were declared.
///
/// Used ONLY when `operator_row_authority` has established from the revision's OWN `std.syntax`
/// that the revision predates the declaration; that revision's parser read `min_bp: 12` for every
/// prefix arm and the literals `21 < min_bp` (call, index), `13 < min_bp` (`as`) and `14 <= min_bp`
/// (the record literal, whose consume-iff-scale row is therefore 13) at each postfix arm. Filling
/// the absent fields with THOSE values preserves revision-specific semantics: the decoded
/// environment, read by this binary's table-driven parser, makes the same consume/decline decisions
/// that revision's own parser made. These are not this revision's powers (18 / 19 / 21 -- see
/// extdeps.languages.dag.syntax); they are the historical ones, and they live here, in the reader
/// of historical wire, and nowhere else.
fn historical_operator_rows(field: &str) -> Vec<serde_json::Value> {
    let row = |symbol: &str, binding_power: i64| serde_json::json!({ "symbol": symbol, "binding_power": binding_power });
    match field {
        "prefix_operators" => vec![row("-", 12), row("!", 12)],
        "postfix_operators" => vec![row("(", 21), row("[", 21), row("as", 13), row("{", 13)],
        other => unreachable!("historical rows requested for unknown field {other}"),
    }
}

/// Decode already-wire-encoded environment bytes into this binary's `ParseEnvironment`.
///
/// The caller supplies the `OperatorRowAuthority` -- which only `decode_environment_value` (and a
/// test that knows the revision's source) can decide, because the decision asks the revision's own
/// tree. Production callers must not hand-pick it; `Declared` is what every current revision gets.
pub fn decode_environment_wire(
    wire: &serde_json::Value,
    revision: &str,
    authority: OperatorRowAuthority,
) -> Result<std::rc::Rc<crate::std_syntax::ParseEnvironment>, EnvironmentLoadRefusal> {
    let mut wire = wire.clone();
    match authority {
        OperatorRowAuthority::Declared => {}
        OperatorRowAuthority::PredatesDeclaration => {
            fill_historical_operator_rows(&mut wire, revision)?
        }
    }
    serde_json::from_value::<crate::std_syntax::ParseEnvironment>(wire)
        .map(std::rc::Rc::new)
        .map_err(|e| EnvironmentLoadRefusal::ValueNotDecodable {
            revision: revision.to_string(),
            cause: e.to_string(),
        })
}

/// Fill the two operator-row fields at the one position they belong to: the `syntax_spec` field of
/// the environment object. Positional, not shape-detected -- whether to fill at all was already
/// decided from the revision's source, and a missing `syntax_spec` here is a refusal, not a walk:
/// an environment without its grammar never decoded quietly into anything.
fn fill_historical_operator_rows(
    wire: &mut serde_json::Value,
    revision: &str,
) -> Result<(), EnvironmentLoadRefusal> {
    let refused = |cause: String| EnvironmentLoadRefusal::ValueNotDecodable {
        revision: revision.to_string(),
        cause,
    };
    let spec = wire
        .get_mut("syntax_spec")
        .and_then(serde_json::Value::as_object_mut)
        .ok_or_else(|| {
            refused(
                "a pre-declaration environment carried no `syntax_spec` object to migrate"
                    .to_string(),
            )
        })?;
    for field in ["prefix_operators", "postfix_operators"] {
        if !spec.contains_key(field) {
            spec.insert(
                field.to_string(),
                serde_json::Value::Array(historical_operator_rows(field)),
            );
        }
    }
    Ok(())
}

/// Evaluate the parse environment out of an already-materialized corpus rooted at `root`.
///
/// Split from acquisition so the decode seam can be exercised against an independent oracle -- the
/// compiled-in `dag_parse_environment()` over the live tree -- without a revision in the way. The
/// revision string here is diagnostic ONLY; callers that mean "the environment AT a revision" must
/// use `load_parse_environment_at`, which selects the source.
pub fn evaluate_environment_in(
    root: &std::path::Path,
    revision: &str,
) -> Result<std::rc::Rc<crate::std_syntax::ParseEnvironment>, EnvironmentLoadRefusal> {
    let (value, ctx) =
        evaluate_owned_item_in(root, ENVIRONMENT_MODULE_PATH, ENVIRONMENT_ITEM, revision)?;
    decode_environment_value(&value, &ctx, revision)
}

/// Evaluate the data item `item`, as declared BY the file `entry_rel`, out of a materialized corpus.
///
/// The one evaluation route for a revision's declared value: the parse environment and the kernel
/// name set both come through here, so ownership and hermeticity are checked once.
fn evaluate_owned_item_in(
    root: &std::path::Path,
    entry_rel: &str,
    item: &str,
    revision: &str,
) -> Result<
    (
        crate::v1_interpreter::Value,
        crate::v1_interpreter::InterpContext,
    ),
    EnvironmentLoadRefusal,
> {
    let entry = root.join(entry_rel);
    if !entry.exists() {
        return Err(EnvironmentLoadRefusal::EnvironmentModuleMissing {
            revision: revision.to_string(),
            path: entry.display().to_string(),
        });
    }
    let dag_root = root.join(DAG_SOURCE_ROOT);
    let entry_display = entry.display().to_string();
    let resolved = super::demand_acquire::resolve_required_lane_entry(
        &[dag_root.display().to_string()],
        &entry_display,
    )
    .map_err(|cause| EnvironmentLoadRefusal::ClosureNotEvaluable {
        revision: revision.to_string(),
        cause,
    })?;
    // HERMETIC, NOT WET. A static declaration has no business acquiring permission to perform host
    // effects while it is being decoded; `Wet` here would let a corpus under examination act during
    // examination.
    let ctx = super::make_eval_context(
        &resolved.graph,
        resolved.source_indices,
        crate::v1_interpreter::ExecutionMode::Hermetic,
    );
    // EXACT OWNERSHIP, NOT A BARE NAME. `eval_data_item_value` resolves by bare name across the
    // closure, so a homonymous item elsewhere in the corpus would silently supply the value. It must
    // come from the declaration that owns it.
    if !super::data_item_declared_in_file(&ctx, item, &entry_display) {
        return Err(EnvironmentLoadRefusal::EnvironmentItemNotOwned {
            revision: revision.to_string(),
            item: item.to_string(),
            module: entry_rel.to_string(),
        });
    }
    let value = crate::v1_interpreter::with_active_context(&ctx, || {
        crate::v1_interpreter::eval_data_item_value(&ctx, item)
    })
    .map_err(|e| EnvironmentLoadRefusal::ClosureNotEvaluable {
        revision: revision.to_string(),
        cause: format!("eval {item}: {e}"),
    })?
    .ok_or_else(|| EnvironmentLoadRefusal::ClosureNotEvaluable {
        revision: revision.to_string(),
        cause: format!("{item} is not a data item in `{entry_rel}`"),
    })?;
    Ok((value, ctx))
}

/// THE LOADER: the parse environment git holds at `revision`.
///
/// The revision selects the bytes. Materialization happens into a temporary directory this function
/// owns and removes, so nothing about the caller's worktree is read or written.
pub fn load_parse_environment_at(
    repo: &std::path::Path,
    revision: &str,
) -> Result<std::rc::Rc<crate::std_syntax::ParseEnvironment>, EnvironmentLoadRefusal> {
    let dest = revision_scratch_root("parse-env");
    // The closure is the REVISION'S, walked out of the revision's own tree: never the live tree's
    // closure archived at another revision.
    let outcome = materialize_revision_closure_at(repo, revision, ENVIRONMENT_MODULE_PATH, &dest)
        .and_then(|()| evaluate_environment_in(&dest, revision));
    let _ = std::fs::remove_dir_all(&dest);
    outcome
}

/// A fresh directory for one revision's materialized tree, owned and removed by the caller.
///
/// UNDER THE WORKSPACE, NOT /tmp. The module index and entry resolver refuse any path outside the
/// workspace root (`repo_relative_path_normalized`), so a corpus materialized into the system temp
/// directory cannot be read by the repository's own machinery. `target/` is where generated and
/// scratch trees already live (`target/stage0-regen-candidate` is the precedent).
fn revision_scratch_root(purpose: &str) -> std::path::PathBuf {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    super::workspace_root().join("target").join(format!(
        "gunbc-{purpose}-{}-{}",
        std::process::id(),
        stamp
    ))
}

/// The repo-relative files that declare the parse environment's closure, per the real resolver.
///
/// ASKED OF THE RESOLVER, NOT LISTED. The closure is 13 modules today and that number appears
/// nowhere: a hardcoded roster would be a second authority for what the grammar depends on and would
/// go stale, silently, the first time `std.syntax` gained an import -- a stale roster still resolves.
/// The resolved graph's own span files ARE the closure.
pub fn environment_closure_paths() -> Result<BTreeSet<String>, EnvironmentLoadRefusal> {
    closure_paths_of(&LiveDagIndex::new())
}

/// The observed environment closure in the live checkout. Historical revisions have their own roots.
#[derive(Default)]
pub struct LiveDagIndex {
    paths: std::cell::OnceCell<BTreeSet<String>>,
}

impl LiveDagIndex {
    pub fn new() -> Self {
        Self::default()
    }
}

fn closure_paths_of(live: &LiveDagIndex) -> Result<BTreeSet<String>, EnvironmentLoadRefusal> {
    if let Some(paths) = live.paths.get() {
        return Ok(paths.clone());
    }
    let root = super::workspace_root();
    let entry_rel = ENVIRONMENT_MODULE_PATH;
    let entry = root.join(entry_rel);
    let resolved = super::demand_acquire::resolve_required_lane_entry(
        &[root.join(DAG_SOURCE_ROOT).display().to_string()],
        &entry.display().to_string(),
    )
    .map_err(|cause| EnvironmentLoadRefusal::ClosureNotEvaluable {
        revision: "live-tree".into(),
        cause,
    })?;
    let mut paths = BTreeSet::new();
    for module in resolved.graph.modules.iter() {
        for item in module.items.iter() {
            let file = item.span.file.clone();
            if let Some(idx) = file.find(&format!("{DAG_SOURCE_ROOT}/")) {
                paths.insert(file[idx..].to_string());
            }
        }
    }
    if paths.is_empty() {
        return Err(EnvironmentLoadRefusal::ClosureNotEvaluable {
            revision: "live-tree".to_string(),
            cause: format!("the resolved closure of {entry_rel} named no files"),
        });
    }
    let _ = live.paths.set(paths.clone());
    Ok(paths)
}

/// Whether two revisions share a parse environment, and the base's environment when they do not.
#[derive(Debug, Clone)]
pub enum EnvironmentAgreement {
    /// Every file declaring the environment is byte-identical across the two revisions.
    ///
    /// Equal object ids are equal content, so the environments are identical BY CONSTRUCTION rather
    /// than by a comparison that could be wrong. Nothing needs loading, and the changed-file
    /// baseline reconstruction stays valid.
    Identical,
    /// The declaring files differ, so the base must be read under its own environment.
    Differs {
        base_environment: std::rc::Rc<crate::std_syntax::ParseEnvironment>,
        differing_paths: Vec<String>,
    },
}

/// Decide whether the base and head grammars agree, loading the base's environment only if not.
///
/// THE CHEAP CHECK COMES FIRST because the expensive one must not be paid on every run: object
/// identity over the closure's files answers "same grammar?" with a handful of `rev-parse` calls,
/// and only a real difference pays for materializing and evaluating the base corpus. The ordinary
/// pull request changes no grammar and therefore costs nothing here.
pub fn environment_agreement(
    repo: &std::path::Path,
    base: &str,
    head: &str,
    live: &LiveDagIndex,
) -> Result<EnvironmentAgreement, EnvironmentLoadRefusal> {
    let closure = closure_paths_of(live)?;
    let mut differing = Vec::new();
    for path in &closure {
        if blob_id_at(repo, base, path)? != blob_id_at(repo, head, path)? {
            differing.push(path.clone());
        }
    }
    if differing.is_empty() {
        return Ok(EnvironmentAgreement::Identical);
    }
    Ok(EnvironmentAgreement::Differs {
        base_environment: load_parse_environment_at(repo, base)?,
        differing_paths: differing,
    })
}

/// The path whose declarations the kernel-name set is derived from.
const KERNEL_TYPES_PATH: &str = "dag/std/types.dag";

/// The data item in `KERNEL_TYPES_PATH` that declares the kernel-name set.
const KERNEL_TYPES_ITEM: &str = "kernel_type_set";

/// Whether the kernel type set this binary carries can speak for both revisions.
///
/// Compare the running compiler kernel names with the base revision. An earlier implementation compared the whole declaring file blob,
/// a byte-level proxy for a name-set fact: every edit to `dag/std/types.dag`, a function body or a
/// comment included, refused the reconstruction although no such edit can change the set.
///
/// Equal blobs still settle it for free, since equal content declares equal sets. Only when the file
/// differs is the base's `kernel_type_set` evaluated out of that revision's own tree and its names
/// compared to this binary's. Distinct sets remain `false` -- threading separate base and head kernel
/// maps is the general repair and not this change's subject -- and an unreadable base set is a
/// refusal, never a substitution of the head's.
pub fn kernel_set_serves_both(
    repo: &std::path::Path,
    base: &str,
    head: &str,
) -> Result<bool, EnvironmentLoadRefusal> {
    let base_blob =
        blob_id_at(repo, base, KERNEL_TYPES_PATH).map_err(|e| as_kernel_set_refusal(base, e))?;
    // THE HEAD'S DECLARATION MUST EXIST. This binary's set speaks for the head only because the
    // head declares it; a head with no declaring file has no authority for the binary to stand in
    // for, so it refuses rather than letting the compiled-in set substitute.
    let head_blob = blob_id_at(repo, head, KERNEL_TYPES_PATH)
        .map_err(|e| as_kernel_set_refusal(head, e))?
        .ok_or_else(|| EnvironmentLoadRefusal::KernelSetNotReadable {
            revision: head.to_string(),
            cause: format!("{KERNEL_TYPES_PATH} does not exist at this revision"),
        })?;
    // Equal CONTENT is the free answer; an absent base is not equal to anything and goes on to the
    // base read, which refuses it.
    if base_blob.as_deref() == Some(head_blob.as_str()) {
        return Ok(true);
    }
    let head_names: BTreeSet<String> = crate::std_types::kernel_type_set()
        .keys()
        .cloned()
        .collect();
    Ok(kernel_names_at(repo, base)? == head_names)
}

/// The kernel names `std.types` declares at `revision`, read from that revision's own tree.
///
/// Same acquisition and evaluation route as the parse environment: materialize the declaring file's
/// closure at the revision, evaluate the item it OWNS (not a bare-name homonym), and remove the tree.
pub fn kernel_names_at(
    repo: &std::path::Path,
    revision: &str,
) -> Result<BTreeSet<String>, EnvironmentLoadRefusal> {
    let dest = revision_scratch_root("kernel-set");
    // The REVISION'S closure of the kernel-types file, walked out of its own tree (see
    // materialize_revision_closure_at), never the live tree's closure archived at another revision.
    let outcome = materialize_revision_closure_at(repo, revision, KERNEL_TYPES_PATH, &dest)
        .and_then(|()| {
            let (value, ctx) =
                evaluate_owned_item_in(&dest, KERNEL_TYPES_PATH, KERNEL_TYPES_ITEM, revision)?;
            let wire = super::value_to_wire_json(&value, &ctx).map_err(|e| {
                EnvironmentLoadRefusal::KernelSetNotReadable {
                    revision: revision.to_string(),
                    cause: format!("wire-encode {KERNEL_TYPES_ITEM}: {e}"),
                }
            })?;
            serde_json::from_value::<std::collections::BTreeMap<String, bool>>(wire)
                .map(|m| m.into_keys().collect())
                .map_err(|e| EnvironmentLoadRefusal::KernelSetNotReadable {
                    revision: revision.to_string(),
                    cause: format!("{KERNEL_TYPES_ITEM} is not a Map<String, Bool>: {e}"),
                })
        });
    let _ = std::fs::remove_dir_all(&dest);
    // ONE SUBJECT, ONE REFUSAL ARM. The shared route reports its failures in the parse
    // environment's vocabulary; left as-is, an unreadable kernel set would reach the operator
    // labelled as an unreadable grammar. Every failure here is about the kernel set.
    outcome.map_err(|e| as_kernel_set_refusal(revision, e))
}

/// Relabel a refusal from the shared acquisition route as the kernel-set refusal it is here.
///
/// ONE SUBJECT, ONE REFUSAL ARM. The shared route is subject-neutral; the kernel guard's caller must
/// still be told that it was the kernel-name set that could not be read. The inner refusal's text is
/// kept as the cause, so the specific failure stays located.
fn as_kernel_set_refusal(
    revision: &str,
    refusal: EnvironmentLoadRefusal,
) -> EnvironmentLoadRefusal {
    match refusal {
        EnvironmentLoadRefusal::KernelSetNotReadable { .. } => refusal,
        other => EnvironmentLoadRefusal::KernelSetNotReadable {
            revision: revision.to_string(),
            cause: environment_load_refusal_text(&other),
        },
    }
}
