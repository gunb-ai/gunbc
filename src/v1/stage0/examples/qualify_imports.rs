//! One-shot source migration. From the repository root, pipe
//! `git ls-files '*.dag'` to the release example with a new output directory.
//! The input stays read-only. Report uncertain sites and return failure even
//! though the rest of the tree is available for a compiler rehearsal.
// A binary entrypoint: it reports each unproven or failed file on stderr while the summary goes
// to stdout. clippy.toml's disallowed-macros reason admits entrypoints by this allow.
#![allow(clippy::disallowed_macros)]
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fs;
use std::io::{self, BufRead};
use std::path::{Component, Path};
use std::rc::Rc;

use v1_compiler::{
    cli_run::{declaration_index::LexicalScopes, derived_row_roster},
    std_import_statement::ParsedImportStatements,
    std_kernel_spelling::kernel_spelling_holds_home,
    std_occurrence_identity::OccurrenceCategory as Category,
    std_types::is_kernel_type,
    v1_compiler_parse as parse, v1_rt,
    v1_std_core::{
        Connective, ExprData, InferredNode, MatchPattern, Node, ParsedModuleItemKind as Item, Token,
    },
};

#[derive(Default, PartialEq)]
struct Header {
    name: String,
    declarations: BTreeSet<String>,
    services: BTreeSet<String>,
    types: BTreeSet<String>,
    products: BTreeSet<String>,
    variants: BTreeSet<String>,
    selected: BTreeMap<String, BTreeSet<String>>,
    whole: BTreeSet<String>,
}

type Span = (usize, usize);

#[derive(Default)]
struct Source {
    header: Header,
    imports: Vec<Span>,
    references: BTreeMap<Span, Role>,
    // A new root must not be captured by a short local in the same scope.
    captures: HashSet<(usize, String)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Role {
    Type,
    Read,
    Pattern,
    Record(Option<usize>),
}

// Parser spans are Unicode scalar offsets. All slices below use byte offsets.
struct Text<'a> {
    source: &'a str,
    offsets: Vec<usize>,
    tokens: Vec<&'a Token>,
}

impl Text<'_> {
    fn at(&self, i: i64) -> usize {
        self.offsets[i as usize]
    }

    fn ident(&self, node: &Node) -> Option<Span> {
        let s = node.ident_span.as_ref()?;
        (s.end > s.start).then(|| (self.at(s.start), self.at(s.end)))
    }

    fn name(&self, node: &Node) -> &str {
        self.ident(node).map_or("", |(a, b)| &self.source[a..b])
    }

    // A qualified literal in the scrutinee of a match or an if condition
    // otherwise parses as the path followed by the enclosing block.
    fn record_end(&self, start: i64) -> Option<usize> {
        let mut depth = 0;
        for token in &self.tokens[self.tokens.partition_point(|t| t.span.start < start)..] {
            match token.text.as_str() {
                "{" => depth += 1,
                "}" => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(self.at(token.span.end));
                    }
                }
                _ => (),
            }
        }
        None
    }

    // A field binding carries its nested pattern outside Node.children.
    // Its own span starts at the label or the positional opening paren.
    fn visit_pattern(&self, pattern: &MatchPattern, start: i64, out: &mut BTreeMap<Span, Role>) {
        let MatchPattern::VariantPattern {
            name,
            field_bindings,
            ..
        } = pattern
        else {
            return;
        };
        let pos = self.at(start);
        if !name.is_empty() && self.source[pos..].starts_with(name) {
            out.insert((pos, pos + name.len()), Role::Pattern);
        }
        for field in field_bindings.iter() {
            let Some(child @ MatchPattern::VariantPattern { .. }) = field.match_pattern.as_deref()
            else {
                continue;
            };
            let index = self
                .tokens
                .partition_point(|token| token.span.start < field.span.start);
            let rest = &self.tokens[index..];
            let value = match rest {
                [open, value, ..] if open.text == "(" => value,
                [_, colon, value, ..] if colon.text == ":" => value,
                _ => continue,
            };
            self.visit_pattern(child, value.span.start, out);
        }
    }

    fn visit(
        &self,
        n: &Node,
        types: bool,
        param: bool,
        condition: bool,
        out: &mut BTreeMap<Span, Role>,
    ) {
        let expr = &*n.expr_data;
        let plain = matches!(expr, ExprData::NoExprData);
        if let Some(span) = self.ident(n) {
            let role = match expr {
                ExprData::ExprCall { .. } | ExprData::ExprVar { .. } => Some(Role::Read),
                ExprData::ExprRecordLit { .. } => Some(Role::Record(if condition {
                    self.record_end(n.span.start)
                } else {
                    None
                })),
                ExprData::NoExprData if types => Some(Role::Type),
                _ => None,
            };
            if let Some(role) = role {
                if let Role::Record(_) = role {
                    if n.name.contains('.') {
                        out.insert((self.at(n.span.start), self.at(n.span.end)), role);
                    } else {
                        out.insert(span, role);
                    }
                } else {
                    out.insert(span, role);
                }
            }
        }
        if let Some(pattern) = n.match_pattern.as_deref() {
            self.visit_pattern(pattern, n.span.start, out);
        }
        for (i, c) in n.children.iter().enumerate() {
            let ty = plain && (types || n.name == "requires")
                || param && i == 0
                || matches!(expr, ExprData::ExprCast) && i > 0;
            self.visit(
                c,
                ty,
                false,
                condition || i == 0 && matches!(expr, ExprData::ExprIf | ExprData::ExprMatch),
                out,
            )
        }
        for c in n.params.iter() {
            self.visit(c, false, true, false, out)
        }
        for c in n
            .properties
            .iter()
            .chain(n.uses.iter())
            .chain(n.body.iter())
            .chain(n.transport.iter())
        {
            self.visit(c, false, false, false, out)
        }
        if let Some(ty) = n.type_annotation.as_ref() {
            self.visit(ty, true, false, false, out)
        }
        if let Some(InferredNode::Resolved { node }) = n.inferred.as_deref() {
            self.visit(node, true, false, false, out)
        }
    }
}

fn read(file: &str, source: &str, sites: bool) -> Result<Source, String> {
    let tokens = v1_compiler::v1_compiler_tokenize::tokenize_module(
        source.to_owned(),
        file.to_owned(),
        v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let lines = v1_compiler::v1_std_core::build_newline_index(file.to_owned(), source.to_owned());
    let indices = v1_rt::rc_map_insert(v1_rt::rc_empty_map(), file.to_owned(), lines);
    let parsed = parse::parse_with_table(
        tokens.clone(),
        indices.clone(),
        v1_compiler::v1_std_core::empty_intern_table(),
    );
    let Some(module) = parsed
        .result
        .module
        .as_ref()
        .filter(|_| parsed.result.error.is_none())
    else {
        return Err(format!("{:?}", parsed.result.error)
            .chars()
            .take(300)
            .collect());
    };
    let text = Text {
        source,
        offsets: source
            .char_indices()
            .map(|(i, _)| i)
            .chain([source.len()])
            .collect(),
        tokens: tokens.tokens.iter().map(Rc::as_ref).collect(),
    };
    let mut result = Source::default();
    let header = &mut result.header;
    header.name = text.name(module).to_owned();
    let extents = parse::parse_import_statement_extents(
        tokens.tokens.clone(),
        indices.clone(),
        v1_compiler::v1_std_core::empty_intern_table(),
    );
    let ParsedImportStatements::ImportStatementsParsed { statements } = &*extents else {
        return Err("unavailable import spans".into());
    };
    if statements.len() != module.params.len() {
        return Err("import spans disagree with parse".into());
    }
    for (imp, node) in statements.iter().zip(module.params.iter()) {
        let home = &imp.imported_module;
        if node.children.is_empty() {
            header.whole.insert(home.clone());
        }
        for c in node.children.iter() {
            header
                .selected
                .entry(text.name(c).to_owned())
                .or_default()
                .insert(home.clone());
        }
        let a = text.at(imp.span.start);
        let mut b = text.at(imp.span.end);
        if source[b..].starts_with("\r\n") {
            b += 2
        } else if source[b..].starts_with('\n') {
            b += 1
        }
        result.imports.push((a, b));
    }
    let visit = sites;
    for n in module.children.iter() {
        let name = text.name(n).to_owned();
        if n.module_item_kind == Item::ModuleItemService {
            header.services.insert(name.clone());
        }
        if n.module_item_kind == Item::ModuleItemTypeDeclaration {
            header.types.insert(name.clone());
            if n.connective == Connective::Conj {
                header.products.insert(name.clone());
            }
        }
        header.declarations.insert(name);
        if n.connective == Connective::Disj {
            header
                .variants
                .extend(n.children.iter().map(|c| text.name(c).to_owned()));
            header
                .declarations
                .extend(n.children.iter().map(|c| text.name(c).to_owned()));
        }
        if visit {
            text.visit(n, false, false, false, &mut result.references)
        }
    }
    if !visit {
        return Ok(result);
    }
    let transport = &parsed.occurrence_transport;
    let scopes = LexicalScopes::new(transport);
    let roots: BTreeSet<_> = header
        .selected
        .values()
        .flatten()
        .chain(header.whole.iter())
        .filter_map(|p| p.split('.').next())
        .collect();
    let end = result.imports.last().map_or(0, |span| span.1);
    let mut skip = HashSet::new();
    for r in transport.references.iter() {
        let span = (
            text.at(r.diagnostic_span.start),
            text.at(r.diagnostic_span.end),
        );
        if span.0 < end || span.0 >= span.1 {
            continue;
        }
        let spelling = &source[span.0..span.1];
        if r.category == Category::TypeOccurrence {
            result.references.entry(span).or_insert(Role::Type);
        }
        if matches!(
            r.category,
            Category::LexicalValueOccurrence | Category::CallableOccurrence
        ) {
            if scopes.shadows(spelling, r) {
                skip.insert(span);
            }
            for root in &roots {
                if scopes.shadows(root, r) {
                    result.captures.insert((span.0, root.to_string()));
                }
            }
        }
    }
    for (i, n) in module.children.iter().enumerate() {
        if let Some(span) = text.ident(n) {
            skip.insert(span);
        }
        // The binder's type parameter has the same spelling as a selected
        // type, but it belongs to this declaration alone.
        if n.params.is_empty() {
            continue;
        }
        let params = v1_compiler::v1_compiler_infer_env::borrowed_generic_param_names(
            n.params.clone(),
            indices.clone(),
        );
        if params.is_empty() {
            continue;
        }
        let start = text.at(n.span.start);
        let end = module
            .children
            .get(i + 1)
            .map_or(source.len(), |next| text.at(next.span.start));
        for (&(a, b), role) in result.references.range((start, 0)..(end, 0)) {
            if *role == Role::Type && params.contains_key(&source[a..b]) {
                skip.insert((a, b));
            }
        }
    }
    result.references.retain(|span, _| !skip.contains(span));
    Ok(result)
}

// Fixture trees are independent universes. A fixture can use a shared module,
// but a fixture declaring the same name cannot change a production edit.
fn scope(path: &str) -> &str {
    if let Some(rest) = path
        .strip_prefix("fixtures/")
        .or_else(|| path.strip_prefix("test/fixture_roots/"))
        .or_else(|| path.strip_prefix("src/v1/stage0/tests/fixtures/"))
    {
        &path[..path.len() - rest.len() + rest.split('/').next().unwrap().len()]
    } else {
        ""
    }
}
#[derive(Default)]
struct Index<'a>(HashMap<(&'a str, &'a str), Option<&'a Header>>);
impl<'a> Index<'a> {
    fn get(&self, group: &str, name: &str) -> Option<&'a Header> {
        self.0
            .get(&(group, name))
            .or_else(|| self.0.get(&("", name)))
            .copied()
            .flatten()
    }
    fn owners(
        &self,
        group: &str,
        home: &str,
        name: &str,
        seen: &mut HashSet<&'a str>,
        out: &mut BTreeSet<&'a str>,
    ) {
        let Some(header) = self.get(group, home) else {
            return;
        };
        if !seen.insert(&header.name) {
            return;
        }
        if header.declarations.contains(name) {
            out.insert(&header.name);
        } else if let Some(paths) = header.selected.get(name) {
            for p in paths {
                self.owners(group, p, name, seen, out);
            }
        }
    }
}

#[derive(Default)]
struct Counts {
    imports: usize,
    sites: usize,
    services: usize,
    problems: usize,
}

fn rewrite(
    file: &str,
    src: &str,
    parsed: &Source,
    index: &Index,
    counts: &mut Counts,
) -> Result<String, String> {
    let h = &parsed.header;
    let group = scope(file);
    let mut changes: Vec<_> = parsed
        .imports
        .iter()
        .map(|&(a, b)| (a, b, String::new()))
        .collect();
    counts.imports += changes.len();
    let mut services = BTreeMap::<&str, BTreeSet<&str>>::new();
    let mut open = BTreeMap::<&str, BTreeSet<&str>>::new();
    for path in h
        .whole
        .iter()
        .chain(h.selected.values().flatten())
        .collect::<BTreeSet<_>>()
    {
        if let Some(target) = index.get(group, path) {
            for name in &target.services {
                services.entry(name).or_default().insert(path);
            }
            if h.whole.contains(path) {
                for name in &target.declarations {
                    open.entry(name).or_default().insert(path);
                }
            }
        }
    }
    let mut failures = BTreeSet::new();
    let mut expected = BTreeMap::new();
    for (&(a, b), role) in &parsed.references {
        let name = &src[a..b];
        if name.is_empty()
            || name.contains('.')
            || src[..a].ends_with(['.', '^'])
            || h.declarations.contains(name)
        {
            continue;
        }
        let mut homes = BTreeSet::new();
        // A service declaration may itself be dotted, e.g. shell.Test.
        // Require the whole service receiver before considering a module.
        let receiver = if *role == Role::Read && src[b..].starts_with('.') {
            let chain = src[a..]
                .split(|c: char| !c.is_alphanumeric() && c != '_' && c != '.')
                .next()
                .unwrap();
            chain
                .rsplit_once('.')
                .map(|(r, _)| r)
                .filter(|r| services.contains_key(r))
        } else {
            None
        };
        if let Some(receiver) = receiver {
            homes.extend(&services[receiver]);
        } else if let Some(paths) = h.selected.get(name) {
            if is_kernel_type(name.to_owned())
                && paths
                    .iter()
                    .all(|p| p == "std.types" || name == "String" && p == "v2.std.text")
            {
                continue;
            }
            let mut seen = HashSet::new();
            for p in paths {
                index.owners(group, p, name, &mut seen, &mut homes);
            }
        } else if let Some(paths) = open.get(name) {
            homes.extend(paths);
        } else {
            continue;
        }
        if homes.len() > 1 {
            // A type and a variant can share the same short name.
            homes.retain(|owner| {
                index.get(group, owner).is_some_and(|target| match role {
                    Role::Type => target.types.contains(name),
                    Role::Pattern => target.variants.contains(name),
                    Role::Read => !target.types.contains(name) || target.variants.contains(name),
                    Role::Record(_) => {
                        target.variants.contains(name) || target.products.contains(name)
                    }
                })
            });
        }
        // A reexport can lead to a kernel declaration (e.g. Bool via
        // v2.std.logic). Consult the same owner table as the checker only
        // after following that path. A foreign homonym stays qualified.
        if matches!(name, "Int" | "Bool")
            && *role == Role::Type
            && homes.len() == 1
            && homes.first().is_some_and(|owner| {
                kernel_spelling_holds_home((*owner).to_owned(), name.to_owned())
            })
        {
            continue;
        }
        if homes.is_empty() {
            // Carry a pre-existing dangling selection with its exact provider.
            // Never turn it into a bare lookup that could select another home.
            if let Some(paths) = h.selected.get(name).filter(|p| p.len() == 1) {
                let target = paths.first().unwrap();
                failures.insert(format!("dangling\t{target}.{name}"));
                homes.insert(target);
            }
        }
        if homes.len() != 1 {
            failures.insert(format!("owner\t{name}\t{homes:?}"));
            continue;
        }
        let owner = *homes.first().unwrap();
        let root = owner.split('.').next().unwrap();
        if parsed.captures.contains(&(a, root.to_owned())) {
            failures.insert(format!("capture\t{a}\t{owner}.{name}"));
            continue;
        }
        expected.insert(a, (format!("{owner}.{name}"), *role));
        if let Role::Record(Some(end)) = role {
            changes.push((a, a, format!("({owner}.")));
            changes.push((*end, *end, ")".into()));
        } else {
            changes.push((a, a, format!("{owner}.")));
        }
        counts.sites += 1;
        if receiver.is_some() {
            counts.services += 1
        }
    }
    for issue in failures {
        eprintln!("unproven\t{file}\t{issue}");
        counts.problems += 1;
    }
    changes.sort();
    let mut out = String::with_capacity(src.len());
    let mut cursor = 0;
    let mut anchors = Vec::new();
    for (a, b, s) in changes {
        if a < cursor {
            return Err(format!("overlapping edits at {a}"));
        }
        out.push_str(&src[cursor..a]);
        if let Some((path, role)) = expected.remove(&a) {
            anchors.push((out.len() + usize::from(s.starts_with('(')), path, role));
        }
        out.push_str(&s);
        cursor = b;
    }
    out.push_str(&src[cursor..]);
    let after = read(file, &out, true)?;
    // Check the new occurrence after the parser has reclassified calls as
    // methods, dotted values as field accesses and qualified record heads
    // as synthetic names. A successful parse on its own is insufficient.
    for (start, path, old_role) in anchors {
        let matched = after
            .references
            .range((start, 0)..=(start, usize::MAX))
            .any(|(&(a, b), role)| {
                let seen = &out[a..b];
                match (old_role, role) {
                    // A service response carries one ExprVar for the full
                    // path. Field-access spines carry one for just the root.
                    (Role::Read, Role::Read) => {
                        seen == path || path.split('.').next() == Some(seen)
                    }
                    (Role::Type, Role::Type)
                    | (Role::Pattern, Role::Pattern)
                    | (Role::Record(_), Role::Record(_)) => seen == path,
                    _ => false,
                }
            });
        if !matched || !out[start..].starts_with(&path) {
            counts.problems += 1;
            eprintln!("changed\t{file}\t{start}\t{path}");
        }
    }
    if !after.imports.is_empty()
        || after.header.declarations != h.declarations
        || after.header.name != h.name
    {
        return Err("module, declaration set or import postcondition".into());
    }
    Ok(out)
}

// Parser nodes are thread-local Rc values. Only owned facts cross this boundary.
fn workers<T: Sync, R: Send>(rows: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        let mut jobs = vec![];
        let n = std::thread::available_parallelism()
            .map_or(1, |n| n.get())
            .min(8);
        // Sizes vary by several orders of magnitude between adjacent trees.
        let next = &next;
        for _ in 0..n {
            let f = &f;
            jobs.push(
                std::thread::Builder::new()
                    .stack_size(64 << 20)
                    .spawn_scoped(s, move || {
                        let mut results = Vec::new();
                        while let Some(row) =
                            rows.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
                        {
                            results.push(f(row));
                        }
                        results
                    })
                    .unwrap(),
            )
        }
        jobs.into_iter().flat_map(|j| j.join().unwrap()).collect()
    })
}

fn main() -> Result<(), String> {
    let arg = std::env::args()
        .nth(1)
        .ok_or("supply a new output directory")?;
    let dest = Path::new(&arg);
    let mut files: Vec<_> = io::stdin()
        .lock()
        .lines()
        .collect::<Result<_, _>>()
        .map_err(|e| e.to_string())?;
    if files.is_empty()
        || files.iter().any(|f| {
            !f.ends_with(".dag")
                || !Path::new(f)
                    .components()
                    .all(|c| matches!(c, Component::Normal(_)))
        })
    {
        return Err("expected repository-relative DAG file names".into());
    }
    files.sort_by_cached_key(|p| std::cmp::Reverse(fs::metadata(p).map_or(0, |m| m.len())));
    fs::create_dir(dest).map_err(|e| e.to_string())?;
    let read_source = |p: &str| fs::read_to_string(p).map_err(|e| format!("{p}: {e}"));
    let rows = workers(&files, |file| {
        let src = read_source(file)?;
        Ok::<_, String>((file.clone(), read(file, &src, true), src))
    })
    .into_iter()
    .collect::<Result<Vec<_>, _>>()?;
    // Every reader, including roster selection, sees exactly the bytes from
    // which the spans were computed.
    let inputs: HashMap<_, _> = rows
        .iter()
        .map(|(file, _, src)| (file.as_str(), src))
        .collect();
    if inputs.len() != files.len() {
        return Err("duplicate input".into());
    }
    let mut generated = vec![];
    for roster in derived_row_roster::DERIVED_ROW_ROSTERS {
        let path = format!("dag/{}/roster.dag", roster.row_dir_rel);
        if let Some(src) = derived_row_roster::roster_from_path_listing(
            &path,
            files.iter().map(String::as_str),
            |p| {
                inputs
                    .get(p)
                    .map(|s| (*s).clone())
                    .ok_or_else(|| format!("unlisted input: {p}"))
            },
        )? {
            generated.push(read(&path, &src, false)?);
        }
    }
    let mut index = Index::default();
    for (group, h) in rows
        .iter()
        .filter_map(|(file, r, _)| Some((scope(file), &r.as_ref().ok()?.header)))
        .chain(generated.iter().map(|r| ("", &r.header)))
    {
        index
            .0
            .entry((group, &h.name))
            .and_modify(|m| *m = None)
            .or_insert(Some(h));
    }
    let mut counts = Counts::default();
    let mut controls = 0;
    let mut errors = 0;
    for result in workers(&rows, |(file, parsed, src)| {
        let mut c = Counts::default();
        let out = dest.join(file);
        let content = match parsed {
            Err(e) => {
                eprintln!("baseline\t{file}\t{e}");
                std::borrow::Cow::Borrowed(src.as_str())
            }
            Ok(p)
                if !p.imports.is_empty()
                    && v1_compiler::cli_run::declaration_index::import_syntax_specimen(file) =>
            {
                eprintln!("syntax-specimen\t{file}\t{} imports", p.imports.len());
                std::borrow::Cow::Borrowed(src.as_str())
            }
            Ok(p) if p.imports.is_empty() => std::borrow::Cow::Borrowed(src.as_str()),
            Ok(p) => match rewrite(file, src, p, &index, &mut c) {
                Ok(s) => std::borrow::Cow::Owned(s),
                Err(e) => {
                    eprintln!("failed\t{file}\t{e}");
                    return Ok(None);
                }
            },
        };
        fs::create_dir_all(out.parent().unwrap())
            .and_then(|_| fs::write(&out, content.as_bytes()))
            .map_err(|e| e.to_string())?;
        Ok::<_, String>(Some((c, parsed.is_err())))
    }) {
        if let Some((c, control)) = result? {
            counts.imports += c.imports;
            counts.sites += c.sites;
            counts.services += c.services;
            counts.problems += c.problems;
            controls += usize::from(control);
        } else {
            errors += 1
        }
    }
    println!("{} files, {controls} original diagnostics, {} derived rosters, {} imports, {} qualified sites including {} service receivers, {} unresolved, {errors} failed",files.len(),generated.len(),counts.imports,counts.sites,counts.services,counts.problems);
    if errors + counts.problems + controls > 0 {
        return Err("review diagnostics before using this output".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_types_keep_their_spelling_only_at_their_own_declarations() {
        let providers = [
            "module std.types\ntype Bool = True | False\n",
            "module v2.std.logic\nimport std.types { Bool }\n",
            "module std.integer\ntype Int = Positive | Negative\n",
            "module v2.std.integer\ntype Int = Positive | Negative\n",
            "module other\ntype Int = A | B\ntype Bool = C | D\n",
        ]
        .map(|s| read("provider.dag", s, false).unwrap().header);
        let mut index = Index::default();
        for header in &providers {
            index.0.insert(("", &header.name), Some(header));
        }
        for (module, name, expected) in [
            ("std.integer", "Int", "Int"),
            ("v2.std.integer", "Int", "Int"),
            ("v2.std.logic", "Bool", "Bool"),
            ("other", "Int", "other.Int"),
            ("other", "Bool", "other.Bool"),
        ] {
            let src = format!(
                "module client\nimport {module} {{ {name} }}\nfn f(x: {name}) -> {name} {{ x }}\n"
            );
            let parsed = read("client.dag", &src, true).unwrap();
            let mut counts = Counts::default();
            let result = rewrite("client.dag", &src, &parsed, &index, &mut counts).unwrap();
            assert_eq!(counts.problems, 0, "{module}");
            assert!(!result.contains("import "), "{result}");
            assert!(
                result.contains(&format!("fn f(x: {expected}) -> {expected} {{ x }}")),
                "{result}"
            );
        }
    }
}
