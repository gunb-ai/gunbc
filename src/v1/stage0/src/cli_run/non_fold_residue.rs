// Split from cli_run.rs (pure code motion; no semantic change).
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
    clippy::disallowed_macros,
    clippy::doc_lazy_continuation,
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
    clippy::redundant_closure,
    clippy::single_char_add_str,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    dead_code,
    unused_mut
)]

use super::*;
use im::HashMap;
use std::collections::BTreeSet;
use std::path::Path;

/// One co-located row as the identity-join prints it: path::fn, reason ident, dissolution ident.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct NfrFrontierTriple {
    pub path: String,
    pub reason: String,
    pub dissolution: String,
}

pub(crate) fn nfr_identity_join_line(t: &NfrFrontierTriple) -> String {
    format!("{}\t{}\t{}", t.path, t.reason, t.dissolution)
}

const NFR_OBSERVING_LAYER_HOST: &str = "dag/gunbc/non_fold_residue.dag";

fn nfr_host_is_forbidden_upstream(host: &str) -> bool {
    host.starts_with("dag/extdeps/") || host.starts_with("src/v2/extdeps/")
}

fn nfr_observing_layer_home_exception(host: &str) -> bool {
    host == NFR_OBSERVING_LAYER_HOST
}

fn nfr_join_site_key(module_rel_path: &str, authored_path: &str) -> String {
    if authored_path.contains("::") {
        authored_path.to_string()
    } else {
        format!("{module_rel_path}::{authored_path}")
    }
}

fn nfr_call_written_with_dots(
    source_indices: &std::rc::Rc<HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>>>,
    value: &std::rc::Rc<crate::v1_std_core::Node>,
    chain: &str,
) -> bool {
    // Written with dots only when the source from the first name to the last IS the chain.
    let head = match super::ref_field_chain_head(value) {
        Some(head) => head,
        None => return false,
    };
    let head_span = match head.ident_span.clone() {
        Some(span) => span,
        None => return false,
    };
    let tail_span = match value.ident_span.clone() {
        Some(span) => span,
        None => return false,
    };
    let index = match source_indices.get(&head_span.file) {
        Some(index) => index.clone(),
        None => return false,
    };
    let joined = std::rc::Rc::new(crate::v1_std_core::SourceSpan {
        file: head_span.file.clone(),
        start: head_span.start,
        end: tail_span.end,
    });
    let text = crate::v1_std_core::source_text_at(index, joined);
    let dense: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    dense == chain
}

fn nfr_expr_ident(
    value: std::rc::Rc<crate::v1_std_core::Node>,
    source_indices: std::rc::Rc<HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>>>,
    field: &str,
    module_rel_path: &str,
) -> Result<String, String> {
    use crate::v1_std_core::{ExprData, LiteralValue};
    match value.expr_data.as_ref() {
        ExprData::ExprVar { .. } | ExprData::ExprCall { .. } => {
            Ok(crate::v1_std_core::authored_name_at(source_indices, value))
        }
        // A qualified reference (`a.b.c`) and a dotted call (`a.b.c(args)`) both unfold their
        // whole spelling through `ref_field_chain` on the node itself, as the reference walk in
        // cli_run.rs does. A method-call node also covers pipe sugar, so a call is admitted only
        // when it was written with dots.
        ExprData::ExprFieldAccess { .. } | ExprData::ExprMethodCall { .. } => {
            match super::ref_field_chain(&value) {
                Some(segs) => {
                    let chain = segs.join(".");
                    if matches!(&*value.expr_data, ExprData::ExprMethodCall { .. })
                        && !nfr_call_written_with_dots(&source_indices, &value, &chain)
                    {
                        return Err(format!(
                            "nfr frontier reader: `{field}` in a row of \
                             {module_rel_path} is not an ident"
                        ));
                    }
                    Ok(chain)
                }
                None => Err(format!(
                    "nfr frontier reader: `{field}` in a `{NON_FOLD_RESIDUE_FRONTIER_DATA_NAME}` \
                     row of {module_rel_path} is not an ident"
                )),
            }
        }
        ExprData::ExprLiteral { value: lit } => match lit.as_ref() {
            LiteralValue::LitStr { value: s } => Ok(s.clone()),
            _ => Err(format!(
                "nfr frontier reader: `{field}` in a `{NON_FOLD_RESIDUE_FRONTIER_DATA_NAME}` row of \
                 {module_rel_path} is not an ident"
            )),
        },
        _ => Err(format!(
            "nfr frontier reader: `{field}` in a `{NON_FOLD_RESIDUE_FRONTIER_DATA_NAME}` row of \
             {module_rel_path} is not an ident"
        )),
    }
}

pub(crate) fn nfr_content_declares_frontier(content: &str) -> bool {
    content.contains(NON_FOLD_RESIDUE_FRONTIER_DATA_NAME)
}

/// Project the path site keys out of a `non_fold_residue_frontier` list of DIRECT record
/// literals via the real front-end. Per-row reasons and dissolution triggers are `.dag`-side
/// facts the host does not consume for the walk. Fail-closed: a parse error, a missing value
/// body, a non-record element, a missing/non-literal `subject.path` field, a duplicate path,
/// an empty list, or (when Required) a row whose path prefix is not this file is a typed
/// `Err` naming the file. A module with no decl is zero rows (`Ok([])`). An empty list decl
/// is dead data (gunbc.design_argument::source_annotations): refuse it and say to delete the decl.
// 🟡 dissolve-on: hand-Rust reader over the `.dag` authority — dissolves with
// `witness_exclusion_rows_from_module_source` when the host consumes an emitted manifest of
// the rows (module-binding supply-carrier pattern), and with the scan below into a pure
// `.dag` Node-tree lens at gunbc#5364. v1 seed-reader change is admissible because it
// unblocks residue burn-down for the v2 program.
pub(crate) fn non_fold_residue_triples_from_module_source_with(
    module_rel_path: &str,
    content: &str,
) -> Result<Vec<NfrFrontierTriple>, String> {
    if !nfr_content_declares_frontier(content) {
        return Ok(Vec::new());
    }
    non_fold_residue_units_from_parse_source(module_rel_path, content)
}

#[cfg(test)]
pub(crate) fn non_fold_residue_units_from_module_source_with(
    module_rel_path: &str,
    content: &str,
) -> Result<Vec<String>, String> {
    Ok(
        non_fold_residue_triples_from_module_source_with(module_rel_path, content)?
            .into_iter()
            .map(|t| t.path)
            .collect(),
    )
}

fn non_fold_residue_units_from_parse_source(
    module_rel_path: &str,
    content: &str,
) -> Result<Vec<NfrFrontierTriple>, String> {
    use crate::v1_std_core::{ExprData, LiteralValue};

    let parsed = parse_data_module("nfr frontier reader", module_rel_path, content)?;
    let source_indices = parsed.source_indices;
    let data_name = NON_FOLD_RESIDUE_FRONTIER_DATA_NAME;
    let mut found = None;
    for item in parsed.items.iter() {
        if item.module_item_kind != crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue {
            continue;
        }
        if item.name.contains(data_name) && item.name != data_name {
            return Err(format!(
                "nfr frontier reader: near-miss data decl `{}` in {module_rel_path} \
                 (only `{data_name}` hosts rows; a similarly spelled data name is refused, \
                 not skipped)",
                item.name
            ));
        }
        if item.name == data_name {
            found = Some(item);
        }
    }
    let Some(item) = found else {
        return Ok(Vec::new());
    };
    let body = item.body.as_ref().ok_or_else(|| {
        format!("nfr frontier reader: `data {data_name}` in {module_rel_path} has no value body")
    })?;
    if !matches!(body.expr_data.as_ref(), ExprData::ExprListLit) {
        return Err(format!(
            "nfr frontier reader: `data {data_name}` in {module_rel_path} is not a list \
                 literal"
        ));
    }
    let mut units = Vec::new();
    let mut seen: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for el in body.children.iter() {
        if !matches!(el.expr_data.as_ref(), ExprData::ExprRecordLit { .. }) {
            return Err(format!(
                "nfr frontier reader: an element of `{data_name}` in {module_rel_path} is \
                     not a record literal (refusing — rows must stay directly host-readable)"
            ));
        }
        let mut path: Option<String> = None;
        let mut reason: Option<String> = None;
        let mut dissolution: Option<String> = None;
        for field in el.children.iter() {
            let fname =
                crate::v1_std_core::field_init_node_name_at(field.clone(), source_indices.clone());
            let value = crate::v1_std_core::field_init_node_value(field.clone());
            if fname == "reason" {
                reason = Some(nfr_expr_ident(
                    value,
                    source_indices.clone(),
                    "reason",
                    module_rel_path,
                )?);
                continue;
            }
            if fname == "dissolution" {
                dissolution = Some(nfr_expr_ident(
                    value,
                    source_indices.clone(),
                    "dissolution",
                    module_rel_path,
                )?);
                continue;
            }
            if fname != "subject" {
                continue;
            }
            match value.expr_data.as_ref() {
                ExprData::ExprRecordLit { .. } => {
                    let variant_name =
                        crate::v1_std_core::authored_name_at(source_indices.clone(), value.clone());
                    if !matches!(
                        variant_name.as_str(),
                        "PathSubject" | "std.roster_frontier.PathSubject"
                    ) {
                        return Err(format!(
                            "nfr frontier reader: `subject` in a `{data_name}` row of \
                                 {module_rel_path} is not PathSubject {{ ... }} \
                                 (authored spellings accepted: `PathSubject`, \
                                 `std.roster_frontier.PathSubject`)"
                        ));
                    }
                    let mut row_path: Option<String> = None;
                    for subfield in value.children.iter() {
                        let subname = crate::v1_std_core::field_init_node_name_at(
                            subfield.clone(),
                            source_indices.clone(),
                        );
                        if subname != "path" {
                            continue;
                        }
                        let path_value =
                            crate::v1_std_core::field_init_node_value(subfield.clone());
                        match path_value.expr_data.as_ref() {
                            ExprData::ExprLiteral { value: lit } => match lit.as_ref() {
                                LiteralValue::LitStr { value: s } => row_path = Some(s.clone()),
                                _ => {
                                    return Err(format!(
                                        "nfr frontier reader: `path` in a `{data_name}` row \
                                         of {module_rel_path} is not a string literal"
                                    ))
                                }
                            },
                            _ => {
                                return Err(format!(
                                    "nfr frontier reader: `path` in a `{data_name}` row of \
                                     {module_rel_path} is not a literal"
                                ))
                            }
                        }
                    }
                    path = Some(row_path.ok_or_else(|| {
                        format!(
                            "nfr frontier reader: `subject` in a `{data_name}` row of \
                                 {module_rel_path} is `PathSubject` but carries no `path` field"
                        )
                    })?);
                }
                _ => {
                    return Err(format!(
                        "nfr frontier reader: `subject` in a `{data_name}` row of \
                         {module_rel_path} is not a record literal"
                    ))
                }
            }
        }
        let authored_path = path.ok_or_else(|| {
            format!(
                "nfr frontier reader: a `{data_name}` row in {module_rel_path} has no \
                     `subject` field"
            )
        })?;
        if nfr_host_is_forbidden_upstream(module_rel_path) {
            return Err(format!(
                "nfr frontier reader: `{data_name}` in {module_rel_path} stores repository \
                 coverage state in an upstream module; the observing layer is \
                 {NFR_OBSERVING_LAYER_HOST}"
            ));
        }
        if authored_path.contains("::") {
            let prefix = authored_path.split("::").next().unwrap_or("");
            if prefix != module_rel_path && !nfr_observing_layer_home_exception(module_rel_path) {
                return Err(format!(
                        "nfr frontier reader: row path {authored_path:?} in {module_rel_path} is not at \
                         home (subject file prefix {prefix:?} must equal the hosting module \
                         path {module_rel_path:?})"
                    ));
            }
        }
        let path = nfr_join_site_key(module_rel_path, &authored_path);
        if !seen.insert(path.clone()) {
            return Err(format!(
                "nfr frontier reader: duplicate path {path:?} in `{data_name}` of \
                     {module_rel_path} (the const this replaced tolerated duplicates; the \
                     typed roster refuses them)"
            ));
        }
        let reason = reason.ok_or_else(|| {
            format!(
                "nfr frontier reader: a `{data_name}` row in {module_rel_path} has no \
                     `reason` ident"
            )
        })?;
        let dissolution = dissolution.ok_or_else(|| {
            format!(
                "nfr frontier reader: a `{data_name}` row in {module_rel_path} has no \
                     `dissolution` ident"
            )
        })?;
        units.push(NfrFrontierTriple {
            path,
            reason,
            dissolution,
        });
    }
    if units.is_empty() {
        return Err(format!(
            "nfr frontier reader: `data {data_name}` in {module_rel_path} is empty; delete the decl \
             (a module with no decl already contributes zero rows)"
        ));
    }
    Ok(units)
}

fn nfr_workspace_carrier_files(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut acquired: Vec<crate::cli_run::derived_row_roster::AcquiredDag> = Vec::new();
    collect_dag_files_result(&root.join("dag"), &mut acquired)?;
    collect_dag_files_result(&root.join("src/v2"), &mut acquired)?;
    let mut files = Vec::new();
    for item in acquired {
        if item.is_derived() {
            continue;
        }
        let content = item.read().map_err(|e| {
            format!(
                "nfr frontier reader: failed to read {}: {e}",
                item.path().display()
            )
        })?;
        let rel = item
            .path()
            .strip_prefix(root)
            .unwrap_or(item.path())
            .to_string_lossy()
            .replace('\\', "/");
        if !nfr_content_declares_frontier(&content) {
            continue;
        }
        files.push((rel, content));
    }
    Ok(files)
}

pub(crate) fn nfr_identity_join_from_files(
    files: &[(String, String)],
) -> Result<Vec<NfrFrontierTriple>, String> {
    let mut all = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for (rel, content) in files {
        if !nfr_content_declares_frontier(content) {
            continue;
        }
        for triple in non_fold_residue_triples_from_module_source_with(rel, content)? {
            if !seen.insert(triple.path.clone()) {
                return Err(format!(
                    "nfr frontier reader: duplicate path {:?} across co-located \
                     `{NON_FOLD_RESIDUE_FRONTIER_DATA_NAME}` lists (first collision involving \
                     {rel}; {})",
                    triple.path,
                    nfr_identity_join_line(&triple)
                ));
            }
            all.push(triple);
        }
    }
    if all.is_empty() {
        return Err(format!(
            "nfr frontier reader: no `data {NON_FOLD_RESIDUE_FRONTIER_DATA_NAME}` rows in the \
             corpus (fail-closed)"
        ));
    }
    Ok(all)
}

pub(crate) fn non_fold_residue_identity_join_triples(
) -> Result<&'static [NfrFrontierTriple], String> {
    static TRIPLES: std::sync::OnceLock<Result<Vec<NfrFrontierTriple>, String>> =
        std::sync::OnceLock::new();
    match TRIPLES.get_or_init(|| {
        nfr_workspace_carrier_files(&process_workspace_root())
            .and_then(|files| nfr_identity_join_from_files(&files))
    }) {
        Ok(v) => Ok(v.as_slice()),
        Err(e) => Err(e.clone()),
    }
}

pub(crate) fn non_fold_residue_roster_entries() -> Result<&'static [String], String> {
    static ENTRIES: std::sync::OnceLock<Result<Vec<String>, String>> = std::sync::OnceLock::new();
    match ENTRIES.get_or_init(|| {
        Ok(non_fold_residue_identity_join_triples()?
            .iter()
            .map(|t| t.path.clone())
            .collect())
    }) {
        Ok(v) => Ok(v.as_slice()),
        Err(e) => Err(e.clone()),
    }
}

pub(crate) fn non_fold_residue_roster_set() -> Result<&'static BTreeSet<String>, String> {
    static SET: std::sync::OnceLock<Result<BTreeSet<String>, String>> = std::sync::OnceLock::new();
    match SET.get_or_init(|| Ok(non_fold_residue_roster_entries()?.iter().cloned().collect())) {
        Ok(s) => Ok(s),
        Err(e) => Err(e.clone()),
    }
}

pub fn non_fold_residue_site_is_rostered(site: &str) -> Result<bool, String> {
    Ok(non_fold_residue_roster_set()?.contains(site))
}

#[cfg(test)]
const NFR_DECL_KEYWORDS: &[&str] = &["fn ", "data ", "type ", "carrier ", "effect "];

/// Does `line` declare `name` as a top-level item? Skips comments and matches only after a keyword.
#[cfg(test)]
fn nfr_line_declares(line: &str, name: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("//") {
        return false;
    }
    match NFR_DECL_KEYWORDS
        .iter()
        .find_map(|kw| trimmed.strip_prefix(kw))
    {
        Some(rest) => {
            rest.starts_with(name)
                && rest.get(name.len()..).is_none_or(|tail| {
                    !tail
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_')
                })
        }
        None => false,
    }
}

/// Semantic discovery floor: every entry resolves to a declaration the module actually declares.
/// Replaces the former `entries.len() >= 64` count floor.
#[cfg(test)]
pub(crate) fn nfr_entries_all_resolve(entries: &[String], root: &Path) -> Result<(), String> {
    for entry in entries {
        let last_sep = entry
            .rfind("::")
            .ok_or_else(|| format!("nfr resolution: entry has no :: separator: {entry}"))?;
        let module_path = &entry[..last_sep];
        let decl_name = &entry[last_sep + 2..];

        let content = std::fs::read_to_string(root.join(module_path)).map_err(|e| {
            format!("nfr resolution: cannot read `{module_path}` for `{entry}`: {e}")
        })?;

        if !content
            .lines()
            .any(|line| nfr_line_declares(line, decl_name))
        {
            return Err(format!(
                "nfr resolution: `{module_path}` does not declare `{decl_name}` (entry: {entry})"
            ));
        }
    }
    Ok(())
}

/// Carrier completeness: every file in the commit under test, under dag/ and src/v2/, that
/// declares the frontier contributes rows to the union. Catches a walk that silently excludes
/// a subtree — including one whose files have vanished from the work tree, because the
/// expected population is enumerated from the commit (git), not from the same filesystem
/// walk the union is built by (two authorities, per gunbc.design_argument::fail_closed).
#[cfg(test)]
pub(crate) fn nfr_carrier_completeness(entries: &[String], root: &Path) -> Result<(), String> {
    let entry_set: BTreeSet<&str> = entries.iter().map(|s| s.as_str()).collect();

    let dag_files = nfr_head_dag_files(root)?;

    let prefix_needle = "subject: std.roster_frontier.PathSubject { path: \"";
    for carrier_rel in dag_files {
        let content = std::fs::read_to_string(root.join(&carrier_rel)).map_err(|e| {
            format!(
                "nfr carrier completeness: `{carrier_rel}` is in the commit under test but \
                 discovery missed it (unreadable): {e}"
            )
        })?;
        // A carrier has a top-level `data non_fold_residue_frontier` declaration (column 0).
        if !content
            .lines()
            .any(|l| l.starts_with("data non_fold_residue_frontier"))
        {
            continue;
        }

        let mut contributed = false;
        for line in content.lines() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            if let Some(pos) = line.find(prefix_needle) {
                let after = &line[pos + prefix_needle.len()..];
                if let Some(end) = after.find('"') {
                    let authored = &after[..end];
                    let full_entry = if authored.contains("::") {
                        authored.to_string()
                    } else {
                        format!("{carrier_rel}::{authored}")
                    };
                    if !entry_set.contains(full_entry.as_str()) {
                        return Err(format!(
                            "nfr carrier completeness: `{carrier_rel}` row `{authored}` \
                             missing from union as `{full_entry}`"
                        ));
                    }
                    contributed = true;
                }
            }
        }

        if !contributed {
            return Err(format!(
                "nfr carrier completeness: `{carrier_rel}` declares frontier but contributed no rows"
            ));
        }
    }
    Ok(())
}

/// Enumerate the `.dag` files the COMMIT UNDER TEST tracks under `dag/` and `src/v2/` — an
/// authority independent of the filesystem walk that built the union, so a carrier deleted
/// from the work tree (or a subtree the walk silently skips) is still demanded.
#[cfg(test)]
fn nfr_head_dag_files(root: &Path) -> Result<Vec<String>, String> {
    let out = std::process::Command::new("git")
        .args([
            "ls-tree",
            "-r",
            "--name-only",
            "HEAD",
            "--",
            "dag",
            "src/v2",
        ])
        .current_dir(root)
        .output()
        .map_err(|e| {
            format!("nfr carrier completeness: cannot enumerate the commit under test via git: {e}")
        })?;
    if !out.status.success() {
        return Err(format!(
            "nfr carrier completeness: `git ls-tree` failed in {}: {}",
            root.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let mut files: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter(|l| l.ends_with(".dag"))
        .map(|l| l.to_string())
        .collect();
    files.sort();
    files.dedup();
    Ok(files)
}
