//! Measurement-harness for v1-one-type-checker first_slice
//! (gunbc.plans.names_without_imports; piece owner sharp-koi-11, PR2
//! full-path-direct-read). Side-by-side measurement of the OLD direct-call
//! argument rule against the ONE-CHECKER candidate over the two source sets
//! (native-seven closure; the v2-bootstrap emitted closures named by
//! gunbc.emitted_subject_build_gate rows via gunbc.instrument_targets
//! self_host_entry / v2_native_cli_entry).
//!
//! Spine symbols (04_infer.dag, anchored by symbol not line; verified by grep
//! at 0cd98f3e249):
//! - OLD rule: `direct_call_argument_inhabitance_diags` ->
//!   `declared_type_obligation_diags` ->
//!   `declared_type_conformance_diags_core` (arm order: cardinality ->
//!   text_crossing_by_identity -> kernel inhabitation -> nominal product).
//!   This harness measures the SAME core relation (`declared_type_obligation_diags`)
//!   on a real per-module `InferScope` rebuilt from `ResolvedGraph.modules`
//!   (TypedModule.type_env / func_env / item_registry), and cross-checks every
//!   measured refusal against the diagnostics compile_to_resolved emitted at
//!   the same span — the pairing cross-check is the discriminating control.
//! - ONE-CHECKER candidate seam: `candidate_verdict_for_site` below. It reads
//!   the target through the spine's own `call_target_for_direct_call` (the
//!   resolver `type_match_for_direct_call_target` is driven with at
//!   04_infer:9244/19720) and refuses exactly where the identity-first reading
//!   has no declared target to check against. PR2's cut-over replaces this one
//!   function; the row pipeline, buckets and tests stay.
//!
//! Buckets per direct-call argument site:
//! - `same`            both rules accept, or both refuse
//! - `one_checker_only` candidate refuses, old rule accepts (MUST be classed)
//! - `old_only`        old rule refuses, candidate accepts
//! - `none`            either side unobserved (no paired observation)
//!
//! Classes for `one_checker_only` (rows keyed on the typed diagnostic variant,
//! never on message substrings; the class label on the NotInhabited variant is
//! read off the structural shape of the declared/produced type nodes):
//! `optional_at_required`, `brand_alias`, `anonymous_record`, `cardinality`,
//! or `new`. A `new` class inside a gate closure is STOP-rule material: the
//! test fails naming the sites and they go to stern-ant-257.
//!
//! print_protocol (one line per site, stdout via --nocapture):
//!   SIDE_BY_SIDE|set=<name>|site=<module.fn#arg_i>|old=<accept|refuse|none>|
//!   one_checker=<accept|refuse|unobserved>|bucket=<same|one_checker_only|
//!   old_only|none>|class=<optional_at_required|brand_alias|anonymous_record|
//!   cardinality|new|none>
//! Run: cargo test -p v1-compiler --test direct_call_one_checker_side_by_side
//!      -- --nocapture
//! Measurement runs are --local from the judging checkout's own build
//! (private target, heavy-fifo, heavy-gate); a remote verdict is not a control
//! for a src/v1 change (fierce-dove-781 ruling 2026-12-17).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer::DeclaredTypeObligation;
use v1_compiler::v1_compiler_infer::DeclaredTypePosition;
use v1_compiler::v1_compiler_infer::{
    call_target_for_direct_call, declared_type_obligation_diags, type_match_for_direct_call_target,
    InferScope,
};
use v1_compiler::v1_compiler_infer_sigs::CallTargetOutcome;
use v1_compiler::v1_compiler_infer_types::{resolved_type, type_node_is_callable};
use v1_compiler::v1_std_core::{
    arg_value, diagnostic_to_message, is_error_diagnostic, CompilerDiagnostic, ErrorNode, ExprData,
    Node, SourceSpan,
};

pub const SOURCE_SETS: [&str; 2] = ["native_seven", "emitted_gate_closure"];

/// Repo root as seen from src/v1/stage0 (CARGO_MANIFEST_DIR).
fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("repo root is three ancestors above src/v1/stage0")
        .to_path_buf()
}

/// The three source roots the gunbc CLI itself is driven with
/// (.github/workflows/fleet-converge.yml: --source-root dag --source-root
/// src/v1 --source-root src/v2).
fn source_roots() -> Vec<PathBuf> {
    let root = repo_root();
    ["dag", "src/v1", "src/v2"]
        .iter()
        .map(|r| root.join(r))
        .collect()
}

/// Resolve a dotted module path to its .dag file across the source roots.
fn module_file(dotted: &str) -> Option<PathBuf> {
    let rel = dotted.replace('.', "/") + ".dag";
    source_roots()
        .iter()
        .map(|r| r.join(&rel))
        .find(|p| p.is_file())
}

/// Transitive import closure of an on-disk .dag file, following `import a.b.c
/// { ... }` lines. Missing targets are collected for reporting, never
/// silently dropped (sharp-koi-11 boundary rule: report rows that name paths
/// that do not exist).
fn import_closure(
    entry: &Path,
    seen: &mut BTreeSet<String>,
    files: &mut Vec<Rc<SourceFile>>,
    missing: &mut Vec<String>,
) {
    let display = entry.display().to_string();
    if !seen.insert(display.clone()) {
        return;
    }
    let content = match fs::read_to_string(entry) {
        Ok(c) => c,
        Err(_) => {
            missing.push(display);
            return;
        }
    };
    // Authoring-path label: repo-root-relative, matching CLI conventions.
    let label = entry
        .strip_prefix(repo_root())
        .unwrap_or(entry)
        .display()
        .to_string()
        .replace('\\', "/");
    files.push(Rc::new(SourceFile {
        path: label.clone(),
        content: content.clone(),
    }));
    for line in content.lines() {
        let t = line.trim_start();
        let rest = match t.strip_prefix("import ") {
            Some(r) => r,
            None => continue,
        };
        let path_token: String = rest
            .chars()
            .take_while(|c| !(c.is_whitespace() || *c == '{'))
            .collect();
        if !path_token.contains('.') {
            continue;
        }
        if let Some(p) = module_file(&path_token) {
            import_closure(&p, seen, files, missing);
        } else {
            missing.push(format!("{label} imports {path_token}"));
        }
    }
}

/// Labels of the native-seven rows in the native_route_reading instrument
/// (records with `node: "native-seven"`, label field `//pkg/...:all`).
fn native_seven_labels() -> Vec<String> {
    let path = repo_root().join("dag/gunbc/roadmap/native_route_reading.dag");
    let content = fs::read_to_string(&path).expect("native_route_reading instrument present");
    let mut labels = BTreeSet::new();
    for block in content.split("NativeRouteReading {").skip(1) {
        let block = block.split('}').next().unwrap_or("");
        if !block.contains("node: \"native-seven\"") {
            continue;
        }
        for line in block.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("label: \"") {
                let label: String = rest.chars().take_while(|c| *c != '"').collect();
                if label.starts_with("//") {
                    labels.insert(label);
                }
            }
        }
    }
    labels.into_iter().collect()
}

/// Entry files named by gunbc.emitted_subject_build_gate rows (via
/// gunbc.instrument_targets self_host_entry / v2_native_cli_entry).
fn gate_closure_entries() -> Vec<String> {
    let mut entries = BTreeSet::new();
    for instrument in [
        "dag/gunbc/emitted_subject_build_gate.dag",
        "dag/gunbc/instrument_targets.dag",
    ] {
        let path = repo_root().join(instrument);
        let content =
            fs::read_to_string(&path).unwrap_or_else(|e| panic!("{instrument} readable: {e}"));
        for line in content.lines() {
            let t = line.trim();
            if !(t.starts_with("fn self_host_entry")
                || t.starts_with("fn v2_native_cli_entry")
                || t.contains("source_root_eval.dag")
                || t.contains("compile_cli.dag"))
            {
                continue;
            }
            if let Some(q1) = t.find('"') {
                let rest = &t[q1 + 1..];
                if let Some(q2) = rest.find('"') {
                    let cand = &rest[..q2];
                    if cand.ends_with(".dag") && !cand.contains("NOT_RECORDED") {
                        entries.insert(cand.to_string());
                    }
                }
            }
        }
    }
    entries.into_iter().collect()
}

fn load_set(set: &str) -> (Vec<Rc<SourceFile>>, Vec<String>) {
    let mut seen = BTreeSet::new();
    let mut files = Vec::new();
    let mut missing = Vec::new();
    match set {
        "native_seven" => {
            for label in native_seven_labels() {
                let module = label
                    .trim_start_matches('/')
                    .split(':')
                    .next()
                    .unwrap_or("");
                if let Some(p) = module_file(module) {
                    import_closure(&p, &mut seen, &mut files, &mut missing);
                } else {
                    missing.push(format!(
                        "native_seven label {label}: no .dag for module {module}"
                    ));
                }
            }
        }
        "emitted_gate_closure" => {
            for entry in gate_closure_entries() {
                let p = repo_root().join(&entry);
                if p.is_file() {
                    import_closure(&p, &mut seen, &mut files, &mut missing);
                } else {
                    missing.push(format!(
                        "emitted_subject_build_gate entry {entry}: not on disk"
                    ));
                }
            }
        }
        other => panic!("unknown source set {other}; SOURCE_SETS is the roster"),
    }
    (files, missing)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Verdict {
    Accept,
    Refuse,
    Unobserved,
}

impl Verdict {
    fn label(&self) -> &'static str {
        match self {
            Verdict::Accept => "accept",
            Verdict::Refuse => "refuse",
            Verdict::Unobserved => "unobserved",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Class {
    None,
    OptionalAtRequired,
    BrandAlias,
    AnonymousRecord,
    Cardinality,
    New,
}

impl Class {
    fn label(&self) -> &'static str {
        match self {
            Class::None => "none",
            Class::OptionalAtRequired => "optional_at_required",
            Class::BrandAlias => "brand_alias",
            Class::AnonymousRecord => "anonymous_record",
            Class::Cardinality => "cardinality",
            Class::New => "new",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SiteRow {
    pub set: String,
    pub module: String,
    pub caller: String,
    pub arg_index: usize,
    pub callee: String,
    pub old: Verdict,
    /// typed diagnostic variants backing an old-rule refusal (row key).
    pub old_variants: Vec<&'static str>,
    pub one_checker: Verdict,
    pub bucket: &'static str,
    pub class: Class,
    pub arg_span: Rc<SourceSpan>,
}

impl SiteRow {
    pub fn protocol_line(&self) -> String {
        format!(
            "SIDE_BY_SIDE|set={}|site={}.{}#{}|callee={}|old={}|one_checker={}|bucket={}|class={}",
            self.set,
            self.module,
            self.caller,
            self.arg_index,
            self.callee,
            self.old.label(),
            self.one_checker.label(),
            self.bucket,
            self.class.label(),
        )
    }
}

fn leaf(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

/// Structural signature of a type node, used ONLY for the class label of the
/// typed NotInhabited variant (rows themselves are keyed on the variant).
fn type_signature(n: &Rc<Node>, depth: u32) -> String {
    if depth > 6 {
        return "…".to_string();
    }
    let kids: Vec<String> = n
        .children
        .iter()
        .chain(n.params.iter())
        .map(|k| type_signature(k, depth + 1))
        .collect();
    format!("{}<{}>", leaf(&n.name), kids.join(","))
}

fn strip_optional(n: &Rc<Node>) -> Rc<Node> {
    let mut cur = n.clone();
    while leaf(&cur.name) == "Optional" && cur.params.len() == 1 {
        cur = cur.params[0].clone();
    }
    cur
}

/// Class of an old-rule refusal from the typed variants + node shapes.
fn classify_refusal(variants: &[&'static str], declared: &Rc<Node>, produced: &Rc<Node>) -> Class {
    if variants.iter().any(|v| *v == "Unmodeled") {
        // A relation gap is STOP-rule material, not a named class.
        return Class::New;
    }
    if !variants.iter().any(|v| *v == "NotInhabited") {
        return Class::None;
    }
    let a = strip_optional(declared);
    let b = strip_optional(produced);
    if type_signature(&a, 0) == type_signature(&b, 0)
        && leaf(&declared.name) != leaf(&produced.name)
    {
        return Class::OptionalAtRequired;
    }
    if type_signature(&a, 0) == type_signature(&b, 0) {
        // Same structure, different heads: brand alias when both are bare
        // nominal references, otherwise anonymous-record shaped.
        if a.params.is_empty() && b.params.is_empty() {
            return Class::BrandAlias;
        }
        return Class::AnonymousRecord;
    }
    if leaf(&a.name) == leaf(&b.name)
        || leaf(&a.name) == "List"
        || leaf(&a.name) == "Map"
        || leaf(&a.name) == "Set"
    {
        return Class::Cardinality;
    }
    Class::New
}

/// The one-checker candidate seam. Reads the target through the spine's own
/// direct-call target resolver (the entry `type_match_for_direct_call_target`
/// is driven with at 04_infer:19720). The identity-first reading refuses
/// exactly where it has no declared target identity to type the call against;
/// the IdentityResolved arm (candidate silent until PR2) and locally-bound or
/// builtin targets are Unobserved (not part of the direct-call population).
/// PR2's cut-over replaces this single function.
fn candidate_verdict_for_site(
    scope: &Rc<InferScope>,
    spelling: &str,
    typed_args: &Rc<im::Vector<Rc<Node>>>,
) -> (Verdict, CallTargetKind) {
    let target = call_target_for_direct_call(scope.clone(), spelling.to_string());
    let kind = match &*target {
        CallTargetOutcome::DeclaredCallableResolved { .. } => {
            // Drive the candidate's own spine arm; Some(()) means the call
            // type synthesized through the borrowed callable signature.
            let matched = type_match_for_direct_call_target(
                scope.type_env.clone(),
                spelling.to_string(),
                target.clone(),
                typed_args.clone(),
                scope.clone(),
            );
            if matched.is_some() {
                (Verdict::Accept, CallTargetKind::Declared)
            } else {
                (Verdict::Refuse, CallTargetKind::Declared)
            }
        }
        CallTargetOutcome::DeclaredCallableIdentityResolved { .. } => {
            (Verdict::Unobserved, CallTargetKind::IdentityResolved)
        }
        CallTargetOutcome::CallableUnresolved { .. }
        | CallTargetOutcome::CallableAmbiguous { .. } => {
            (Verdict::Refuse, CallTargetKind::UnresolvedTarget)
        }
        CallTargetOutcome::BuiltinCallableResolved { .. } => {
            (Verdict::Unobserved, CallTargetKind::Builtin)
        }
        CallTargetOutcome::LocallyBoundCallee { .. }
        | CallTargetOutcome::LocallyBoundBindingMissing { .. } => {
            (Verdict::Unobserved, CallTargetKind::LocallyBound)
        }
    };
    // Silence the unused binding when the declared arm does not consume sig.
    let _ = &scope;
    kind
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum CallTargetKind {
    Declared,
    IdentityResolved,
    UnresolvedTarget,
    Builtin,
    LocallyBound,
}

fn variant_name(d: &Rc<CompilerDiagnostic>) -> Option<&'static str> {
    match &**d {
        CompilerDiagnostic::DeclaredTypeNotInhabited { .. } => Some("NotInhabited"),
        CompilerDiagnostic::DeclaredTypeInhabitanceUndecided { .. } => Some("Undecided"),
        CompilerDiagnostic::DeclaredTypeInhabitanceUnmodeled { .. } => Some("Unmodeled"),
        _ => None,
    }
}

fn diag_span(d: &Rc<CompilerDiagnostic>) -> Option<Rc<SourceSpan>> {
    match &**d {
        CompilerDiagnostic::DeclaredTypeNotInhabited { span, .. }
        | CompilerDiagnostic::DeclaredTypeInhabitanceUndecided { span, .. }
        | CompilerDiagnostic::DeclaredTypeInhabitanceUnmodeled { span, .. } => Some(span.clone()),
        _ => None,
    }
}

fn is_direct_call_argument_diag(d: &Rc<ErrorNode>) -> bool {
    let msg = diagnostic_to_message(d.diagnostic.clone());
    variant_name(&d.diagnostic).is_some() && msg.contains("direct call argument")
}

/// Recursively visit expression nodes under a top-level item.
fn visit_exprs(n: &Rc<Node>, out: &mut Vec<Rc<Node>>) {
    for c in n.children.iter() {
        visit_exprs(c, out);
    }
    for p in n.params.iter() {
        visit_exprs(p, out);
    }
    for u in n.uses.iter() {
        visit_exprs(u, out);
    }
    for pr in n.properties.iter() {
        visit_exprs(pr, out);
    }
    if let Some(b) = &n.body {
        visit_exprs(b, out);
    }
    if let Some(t) = &n.transport {
        visit_exprs(t, out);
    }
    if let Some(t) = &n.type_annotation {
        visit_exprs(t, out);
    }
    if matches!(&*n.expr_data, ExprData::ExprCall { .. }) {
        out.push(n.clone());
    }
}

fn find_callee(
    graph: &v1_compiler::v1_compiler_infer_items::ResolvedGraph,
    caller_module: &str,
    spelling: &str,
) -> Option<(String, Rc<Node>)> {
    for m in graph.modules.iter() {
        let mod_name = m.func_env.name.clone();
        for item in m.items.iter() {
            let full = format!("{mod_name}.{}", item.name);
            let direct = full == spelling;
            let local = mod_name == caller_module && item.name == leaf(spelling);
            if (direct || local) && !item.params.is_empty() {
                return Some((mod_name.clone(), item.clone()));
            }
        }
    }
    None
}

pub struct Measurement {
    pub rows: Vec<SiteRow>,
    pub compile_error_diags: Rc<Vec<Rc<ErrorNode>>>,
    pub missing_paths: Vec<String>,
}

/// The single measurement pass over one source set.
pub fn measure_source_set(set: &str) -> Measurement {
    let (files, missing_paths) = load_set(set);
    measure_files_inner(set, files, false, missing_paths)
}

fn measure_files_inner(
    set: &str,
    files: Vec<Rc<SourceFile>>,
    panic_on_no_graph: bool,
    mut missing_paths: Vec<String>,
) -> Measurement {
    if files.is_empty() {
        return Measurement {
            rows: Vec::new(),
            compile_error_diags: Rc::new(vec![]),
            missing_paths,
        };
    }
    let resolved = compile_to_resolved(Rc::new(files.into()));
    let compile_error_diags: Rc<Vec<Rc<ErrorNode>>> = Rc::new(
        resolved
            .diagnostics
            .iter()
            .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
            .cloned()
            .collect(),
    );
    let graph = match &resolved.graph {
        Some(g) => g.clone(),
        None => {
            if panic_on_no_graph {
                for d in compile_error_diags.iter() {
                    println!(
                        "SIDE_BY_SIDE_COMPILE_DIAG|set={set}|{}",
                        diagnostic_to_message(d.diagnostic.clone())
                    );
                }
                panic!("fixture set {set} must typecheck far enough to build a resolved graph");
            }
            return Measurement {
                rows: Vec::new(),
                compile_error_diags,
                missing_paths,
            };
        }
    };
    let mut rows = Vec::new();
    for module in graph.modules.iter() {
        let scope = Rc::new(InferScope {
            type_env: module.type_env.clone(),
            func_env: module.func_env.clone(),
            locals: Rc::new(im::HashMap::new()),
            body_locals: Rc::new(im::HashMap::new()),
            match_bound_names: Rc::new(im::HashMap::new()),
            module_name: module.func_env.name.clone(),
            service_registry: Rc::new(im::HashMap::new()),
            item_registry: module.item_registry.clone(),
            lambda_param_provenance: Rc::new(im::HashMap::new()),
            caller_decl_name: String::new(),
            in_flight_lambda_param_names: Rc::new(im::Vector::new()),
            enclosing_declared_type_param_names: Rc::new(im::Vector::new()),
        });
        for item in module.items.iter() {
            if item.module_item_kind
                != v1_compiler::v1_std_core::ParsedModuleItemKind::ModuleItemFunction
            {
                continue;
            }
            let mut calls = Vec::new();
            visit_exprs(item, &mut calls);
            for call in calls {
                let spelling = call.name.clone();
                let typed_args = call.params.clone();
                let (cand, target_kind) =
                    candidate_verdict_for_site(&scope, &spelling, &typed_args);
                if target_kind == CallTargetKind::Builtin
                    || target_kind == CallTargetKind::LocallyBound
                {
                    continue; // not the direct-call declared population
                }
                let callee = match find_callee(&graph, &module.func_env.name, &spelling) {
                    Some(c) => c,
                    None => continue, // target does not name a module-level fn
                };
                for (i, arg) in typed_args.iter().enumerate() {
                    let arg_value_node = arg_value(arg.clone());
                    let declared = match callee
                        .1
                        .params
                        .get(i)
                        .cloned()
                        .and_then(|p| p.type_annotation.clone())
                    {
                        Some(d) => d,
                        // No declared formal type at this position: the
                        // obligation cannot be stated; site is unpaired.
                        None => continue,
                    };
                    let produced = resolved_type(arg_value_node.clone());
                    // Spine skip prelude (direct_call_argument_inhabitance_diags):
                    // callable formals / callable argument values are skipped.
                    // The spine uses type_node_is_arrow on the argument value
                    // type; type_node_is_callable on the produced node is the
                    // equivalent test available to the harness.
                    if type_node_is_callable(declared.clone())
                        || type_node_is_callable(produced.clone())
                    {
                        rows.push(SiteRow {
                            set: set.to_string(),
                            module: module.func_env.name.clone(),
                            caller: item.name.clone(),
                            arg_index: i,
                            callee: spelling.clone(),
                            old: Verdict::Unobserved,
                            old_variants: vec![],
                            one_checker: cand.clone(),
                            bucket: "none",
                            class: Class::None,
                            arg_span: arg_value_node.span.clone(),
                        });
                        continue;
                    }
                    let diags = declared_type_obligation_diags(
                        Rc::new(DeclaredTypeObligation {
                            position: DeclaredTypePosition::PositionDirectCallArgument,
                            subject: format!("{}.{}#{}", module.func_env.name, item.name, i),
                            declared: declared.clone(),
                            produced: produced.clone(),
                            span: arg_value_node.span.clone(),
                        }),
                        scope.clone(),
                    );
                    let variants: Vec<&'static str> = diags
                        .iter()
                        .filter_map(|d| variant_name(&d.diagnostic))
                        .collect();
                    let any_refuse = variants.iter().any(|v| *v == "NotInhabited");
                    let old = if any_refuse {
                        Verdict::Refuse
                    } else if variants.is_empty() {
                        Verdict::Accept
                    } else {
                        // Undecided asserts no verdict in either direction.
                        Verdict::Unobserved
                    };
                    let bucket = match (&old, &cand) {
                        (Verdict::Accept, Verdict::Accept) | (Verdict::Refuse, Verdict::Refuse) => {
                            "same"
                        }
                        (Verdict::Accept, Verdict::Refuse) => "one_checker_only",
                        (Verdict::Refuse, Verdict::Accept) => "old_only",
                        _ => "none",
                    };
                    let class = match bucket {
                        "one_checker_only" => {
                            if target_kind == CallTargetKind::UnresolvedTarget {
                                Class::New
                            } else {
                                classify_refusal(&variants, &declared, &produced)
                            }
                        }
                        _ if old == Verdict::Refuse => {
                            classify_refusal(&variants, &declared, &produced)
                        }
                        _ => Class::None,
                    };
                    rows.push(SiteRow {
                        set: set.to_string(),
                        module: module.func_env.name.clone(),
                        caller: item.name.clone(),
                        arg_index: i,
                        callee: spelling.clone(),
                        old,
                        old_variants: variants,
                        one_checker: cand.clone(),
                        bucket,
                        class,
                        arg_span: arg_value_node.span.clone(),
                    });
                }
            }
        }
    }
    for row in rows.iter() {
        println!("{}", row.protocol_line());
    }
    for m in missing_paths.iter() {
        println!("SIDE_BY_SIDE_MISSING|set={set}|path={m}");
    }
    missing_paths.sort();
    missing_paths.dedup();
    Measurement {
        rows,
        compile_error_diags,
        missing_paths,
    }
}

/// Stable entry point (sharp-koi-11 chain slot): one instrument pass over one
/// source set; prints the protocol lines and returns them.
pub fn side_by_side_direct_call_verdicts(source_set: &str) -> Vec<String> {
    measure_source_set(source_set)
        .rows
        .iter()
        .map(|r| r.protocol_line())
        .collect()
}

// ---------------------------------------------------------------- fixtures --

fn src(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

/// Discriminating fixture: one accepted call, one Optional-at-required call
/// (the old rule's first arm refuses it: cardinality-shaped NotInhabited), and
/// one brand-alias call (same structure, different nominal head) whose verdict
/// the two rules need not agree on. Cells below pin what the spine's own
/// arms guarantee and cross-check every refusal against compile diagnostics,
/// so any mispairing of (callee, arg, span) turns a cell red.
fn discriminating_fixture() -> Vec<Rc<SourceFile>> {
    vec![
        src(
            "sbs_prov.dag",
            concat!(
                "module sbs.prov\n",
                "type Widget { w: Int }\n",
                "type Gadget { w: Int }\n",
                "fn take_widget(x: Widget) -> Int { x.w }\n",
                "fn want_int(n: Int) -> Int { n }\n",
                "fn wrap_optional(o: Optional<Int>) -> Optional<Int> { o }\n",
            ),
        ),
        src(
            "sbs_call.dag",
            concat!(
                "module sbs.call\n",
                "import sbs.prov { Gadget, Optional, Widget, take_widget, want_int, wrap_optional }\n",
                "fn accept_site() -> Int { let w: Widget = Widget { w: 1 }; take_widget(w) }\n",
                "fn optional_site() -> Int { want_int(wrap_optional(3)) }\n",
                "fn brand_site() -> Int { let g: Gadget = Gadget { w: 2 }; take_widget(g) }\n",
            ),
        ),
    ]
}

fn fixture_rows() -> Vec<SiteRow> {
    measure_files("sbs_fixture", discriminating_fixture())
}

fn measure_files(set: &str, files: Vec<Rc<SourceFile>>) -> Vec<SiteRow> {
    measure_files_inner(set, files, true, Vec::new()).rows
}

fn compile_diagnostics_for(files: &[Rc<SourceFile>]) -> Rc<Vec<Rc<ErrorNode>>> {
    let resolved = compile_to_resolved(Rc::new(files.to_vec().into()));
    Rc::new(
        resolved
            .diagnostics
            .iter()
            .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
            .cloned()
            .collect(),
    )
}

// ------------------------------------------------------------------- tests --

/// The accept cell and the optional-at-required cell pin ground truth from the
/// old spine's own arms; the brand cell is reported and attribution-cross-
/// checked. Every old=refuse row must have a compile diagnostic with the same
/// typed variant at the same span (and vice versa for direct-call-argument
/// diags), so any mispairing of site to diagnostic fails this test.
#[test]
fn discriminating_fixture_pairs_and_pins_known_cells() {
    let rows = fixture_rows();
    let diag_source = discriminating_fixture();
    let compile_diags = compile_diagnostics_for(&diag_source);

    assert!(
        rows.iter().any(|r| r.caller == "accept_site"),
        "accept_site must produce at least one measured argument site; got {rows:?}"
    );
    let accept = rows
        .iter()
        .find(|r| r.caller == "accept_site")
        .expect("accept_site row");
    assert_eq!(
        accept.old,
        Verdict::Accept,
        "accept_site must accept under the old rule"
    );
    assert_eq!(
        accept.one_checker,
        Verdict::Accept,
        "accept_site must accept under the candidate reading"
    );
    assert_eq!(accept.bucket, "same");

    let optional = rows
        .iter()
        .find(|r| r.caller == "optional_site")
        .expect("optional_site row");
    assert_eq!(
        optional.old,
        Verdict::Refuse,
        "optional-at-required: the old rule's first arm refuses a lifted Optional at a required Int"
    );
    assert_eq!(
        optional.class,
        Class::OptionalAtRequired,
        "optional-at-required cell must be classed from the typed variant + shapes"
    );

    let brand = rows
        .iter()
        .find(|r| r.caller == "brand_site")
        .expect("brand_site row");
    assert_ne!(
        brand.old,
        Verdict::Unobserved,
        "brand_site must be observed by the old rule (accept or refuse); Unobserved means the site lost its obligation"
    );
    // The two rules MAY disagree on the brand alias; that is the measurement.
    // What must hold: the bucket is consistent with the pair, and a candidate
    // refusal carries a class (never `none`), or it is the unresolved-target
    // STOP shape.
    match brand.bucket {
        "same" => {
            assert_eq!(brand.old, brand.one_checker);
        }
        "one_checker_only" => {
            assert_ne!(brand.class, Class::None, "one_checker_only must be classed");
        }
        "old_only" => {}
        other => panic!("unexpected brand bucket {other}"),
    }

    // Pairing cross-check for every row in the fixture.
    for row in rows.iter() {
        if row.old == Verdict::Refuse {
            assert!(
                compile_diags.iter().any(|d| {
                    diag_span(&d.diagnostic).map(|s| s == row.arg_span).unwrap_or(false)
                        && variant_name(&d.diagnostic).map(|v| row.old_variants.contains(&v))
                            .unwrap_or(false)
                }),
                "old=refuse at {}.{}#{} has no matching compile diagnostic (variant+span); pairing is wrong: {:?}",
                row.module,
                row.caller,
                row.arg_index,
                row
            );
        }
    }
    for d in compile_diags.iter() {
        if is_direct_call_argument_diag(d) {
            assert!(
                rows.iter().any(|r| r.old == Verdict::Refuse
                    && diag_span(&d.diagnostic).map(|s| s == r.arg_span).unwrap_or(false)),
                "compile emits a direct-call-argument refusal at a span the harness did not pair: {}",
                diagnostic_to_message(d.diagnostic.clone())
            );
        }
    }
}

/// The native-seven closure runs the same pipeline; the pairing cross-check
/// must hold there too, and one_checker_only rows must be classed.
#[test]
fn native_seven_closure_measured_and_paired() {
    let m = measure_source_set("native_seven");
    assert!(
        m.missing_paths.is_empty(),
        "native_seven loader named missing paths (report to stern-ant-257): {:?}",
        m.missing_paths
    );
    assert!(
        !m.rows.is_empty(),
        "native_seven produced no measured direct-call sites"
    );
    assert!(
        m.rows.iter().any(|r| r.bucket != "none"),
        "native_seven produced no paired observation (every row none) — harness is decoration"
    );
    pairing_invariants(&m);
}

/// The v2-bootstrap emitted closures named by gunbc.emitted_subject_build_gate
/// rows. STOP rule: a one_checker_only refusal classed `new` inside a gate
/// closure fails here with its sites for stern-ant-257.
#[test]
fn emitted_gate_closure_measured_and_paired() {
    let m = measure_source_set("emitted_gate_closure");
    assert!(
        m.missing_paths.is_empty(),
        "emitted_gate_closure loader named paths that do not exist on disk \
         (report to stern-ant-257 per boundary): {:?}",
        m.missing_paths
    );
    assert!(
        !m.rows.is_empty(),
        "emitted_gate_closure produced no measured direct-call sites"
    );
    pairing_invariants(&m);
    let stops: Vec<&SiteRow> = m
        .rows
        .iter()
        .filter(|r| r.bucket == "one_checker_only" && r.class == Class::New)
        .collect();
    assert!(
        stops.is_empty(),
        "STOP rule: one_checker_only refusals classed new inside a gate closure; \
         send these sites to stern-ant-257: {:?}",
        stops.iter().map(|r| r.protocol_line()).collect::<Vec<_>>()
    );
}

fn pairing_invariants(m: &Measurement) {
    for row in m.rows.iter() {
        if row.old == Verdict::Refuse {
            assert!(
                m.compile_error_diags.iter().any(|d| {
                    diag_span(&d.diagnostic)
                        .map(|s| s == row.arg_span)
                        .unwrap_or(false)
                        && variant_name(&d.diagnostic)
                            .map(|v| row.old_variants.contains(&v))
                            .unwrap_or(false)
                }),
                "old=refuse at {}.{}#{} (callee {}) has no matching compile diagnostic; \
                 pairing is wrong: {}",
                row.module,
                row.caller,
                row.arg_index,
                row.callee,
                row.protocol_line()
            );
        }
        if row.bucket == "one_checker_only" {
            assert_ne!(
                row.class,
                Class::None,
                "one_checker_only row must be classed: {}",
                row.protocol_line()
            );
        }
        if row.bucket == "same" {
            assert_eq!(
                row.old,
                row.one_checker,
                "same row pair diverged: {}",
                row.protocol_line()
            );
        }
    }
    for d in m.compile_error_diags.iter() {
        if is_direct_call_argument_diag(d) {
            assert!(
                m.rows.iter().any(|r| r.old == Verdict::Refuse
                    && diag_span(&d.diagnostic)
                        .map(|s| s == r.arg_span)
                        .unwrap_or(false)),
                "compile emits a direct-call-argument refusal the harness did not pair: {}",
                diagnostic_to_message(d.diagnostic.clone())
            );
        }
    }
}
