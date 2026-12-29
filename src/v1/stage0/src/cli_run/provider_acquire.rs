//! Seed-growth receipt: `gunbc.generated_provider_acquire_seed_growth`.

use super::entry_resolve::{ParsedFileReferences, ResolveFailure};
use crate::std_generated_provider::{
    stalled_acquisition_step, GeneratedProviderDemand, ProviderAcquisitionStep, ProviderModuleFact,
    ProviderPoolObservation,
};
use crate::v1_compiler_compile::{
    self as compile, CompilePipelineOptions, ResolvedPipelineResult, SourceFile,
};
use crate::v1_compiler_infer;
use crate::v1_compiler_infer_items::TypedModule;
use crate::v1_std_core::{ErrorNode, NewlineIndex};
use im::HashMap;
use std::rc::Rc;

pub(crate) type ProviderDemands = Rc<im::Vector<Rc<GeneratedProviderDemand>>>;

/// What one checked closure owes, as the model decided it.
pub(crate) enum ClosureProviderStep {
    /// Every demanded declaration is in the closure: the closure is at its fixed point.
    Complete,
    /// These modules are outside the closure and in the pool; acquire them and check again.
    Acquire(Vec<String>),
    /// At least one demanded declaration is unavailable: one `GeneratedProviderUnavailable`
    /// diagnostic per demanding site, rendered by the caller like any other blocking diagnostic.
    Refused(Rc<im::Vector<Rc<ErrorNode>>>),
}

/// WHAT A BUILDER'S POOL CAN ANSWER for one demanded module outside the closure. There is no
/// ambiguous arm, and that is an admitted fact of both pools rather than an omission: the entry
/// index refuses two files for one module path when it is built (`module_source_identity`), and
/// the witness-root module index panics on the same collision (`insert_module_path`), so neither
/// pool can hold several candidates by the time a demand reaches it.
pub(crate) enum PoolAnswer {
    Holds,
    Lacks,
    /// The pool names the module and its source cannot be read.
    Unreadable,
}

fn pool_observation(module_path: &str, answer: PoolAnswer) -> Rc<ProviderPoolObservation> {
    Rc::new(ProviderPoolObservation {
        module_path: module_path.to_string(),
        fact: Rc::new(match answer {
            PoolAnswer::Holds => ProviderModuleFact::ModuleInPool,
            PoolAnswer::Lacks => ProviderModuleFact::ModuleNotInPool,
            PoolAnswer::Unreadable => ProviderModuleFact::ModuleUnreadableInPool,
        }),
    })
}

/// Judge a checked closure. The builder answers for every demanded module path (the model reads
/// the closure fact first, so an answer for a module already in the closure is never used);
/// `diagnostics` are the closure's own, from which the model reads refused declarations.
pub(crate) fn judge_closure(
    demands: &ProviderDemands,
    modules: Rc<im::Vector<Rc<TypedModule>>>,
    diagnostics: Rc<im::Vector<Rc<ErrorNode>>>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pool: &dyn Fn(&str) -> PoolAnswer,
) -> ClosureProviderStep {
    let mut answered: Vec<String> = Vec::new();
    let mut observations: im::Vector<Rc<ProviderPoolObservation>> = im::Vector::new();
    for d in demands.iter() {
        let module_path = d.declaration.module_path.clone();
        if !answered.contains(&module_path) {
            observations.push_back(pool_observation(&module_path, pool(&module_path)));
            answered.push(module_path);
        }
    }
    let step = v1_compiler_infer::closure_provider_acquisition_step(
        demands.clone(),
        modules,
        diagnostics,
        source_indices,
        Rc::new(observations),
    );
    step_outcome(step)
}

/// The model's refusal for an acquisition whose pool closures added nothing.
pub(crate) fn stalled(demands: &ProviderDemands, modules: &[String]) -> ClosureProviderStep {
    step_outcome(stalled_acquisition_step(
        demands.clone(),
        Rc::new(modules.iter().cloned().collect()),
    ))
}

fn step_outcome(step: Rc<ProviderAcquisitionStep>) -> ClosureProviderStep {
    match step.as_ref() {
        ProviderAcquisitionStep::AcquisitionComplete => ClosureProviderStep::Complete,
        ProviderAcquisitionStep::AcquireModules { modules } => {
            let mut out = vec![modules.head.clone()];
            out.extend(modules.tail.iter().cloned());
            ClosureProviderStep::Acquire(out)
        }
        ProviderAcquisitionStep::ProviderAcquisitionRefused { .. } => ClosureProviderStep::Refused(
            v1_compiler_infer::generated_provider_unavailable_diagnostics(step.clone()),
        ),
    }
}

/// The parse of one snapshot, in the symbol and occurrence namespace of this batch.
pub(super) struct ParsedSource {
    source: Rc<SourceFile>,
    result: Rc<compile::ParseResult>,
    module: Option<Rc<compile::ModuleOccurrenceInput>>,
    pub(super) lines: Rc<NewlineIndex>,
    references: std::cell::RefCell<Option<ReferenceReading>>,
}

/// A dotted head can change from a value to a module path when a provider enters the closure.
/// Only module names actually consulted by the structural walk can change its result.
struct ReferenceReading {
    module: String,
    names: std::collections::HashMap<String, bool>,
    result: Result<Rc<ParsedFileReferences>, String>,
}

impl ParsedSource {
    pub(super) fn tree(&self) -> Result<Rc<crate::v1_std_core::Node>, String> {
        super::entry_resolve::located_module(&self.result, &self.lines)
    }

    pub(super) fn with_items(
        &self,
        items: im::Vector<Rc<crate::v1_std_core::Node>>,
    ) -> Result<Rc<Self>, String> {
        let tree = Rc::new(crate::v1_std_core::Node {
            children: Rc::new(items),
            ..(*self.tree()?).clone()
        });
        Ok(Rc::new(Self {
            source: self.source.clone(),
            result: Rc::new(compile::ParseResult {
                module: Some(tree.clone()),
                error: self.result.error.clone(),
            }),
            module: self.module.as_ref().map(|input| {
                Rc::new(compile::ModuleOccurrenceInput {
                    module: tree,
                    occurrence_transport: input.occurrence_transport.clone(),
                })
            }),
            lines: self.lines.clone(),
            references: Default::default(),
        }))
    }

    pub(super) fn references(
        &self,
        module: &str,
        names: &std::collections::HashSet<String>,
    ) -> Result<Rc<ParsedFileReferences>, String> {
        let mut cached = self.references.borrow_mut();
        if let Some(row) = cached.as_ref() {
            if row.module == module
                && row
                    .names
                    .iter()
                    .all(|(name, held)| names.contains(name) == *held)
            {
                return row.result.clone();
            }
        }
        let reading = self.read_references(module, names)?;
        let result = reading.result.clone();
        *cached = Some(reading);
        result
    }

    fn read_references(
        &self,
        module: &str,
        names: &std::collections::HashSet<String>,
    ) -> Result<ReferenceReading, String> {
        let mut observed = std::collections::HashMap::new();
        let result = super::entry_resolve::parsed_file_references_in_tree(
            module,
            &mut |name| {
                if let Some(held) = observed.get(name) {
                    return *held;
                }
                let held = names.contains(name);
                observed.insert(name.to_owned(), held);
                held
            },
            &self.tree()?,
            &self.lines,
        )
        .map(Rc::new);
        Ok(ReferenceReading {
            module: module.to_owned(),
            names: observed,
            result,
        })
    }

    /// This projection contains names and source spans only. Parser symbols,
    /// occurrence IDs and the surrounding provider graph belong to this load.
    pub(super) fn declaration_product(
        &self,
        module: &str,
        names: &std::collections::HashSet<String>,
    ) -> Result<DeclarationProduct, String> {
        let reading = self.read_references(module, names)?;
        let refs = reading.result?;
        let reads = crate::v1_compiler_infer_demand_key::declaration_reads(
            module.to_owned(),
            self.tree()?.children.clone(),
            Rc::new(refs.positions.callees.iter().cloned().collect()),
            Rc::new(refs.cast_targets.iter().cloned().collect()),
            Rc::new(im::hashmap! {self.lines.file.clone()=>self.lines.clone()}),
        );
        Ok(DeclarationProduct {
            observed: reading.names,
            refs,
            reads,
        })
    }
}

#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct DeclarationProduct {
    observed: std::collections::HashMap<String, bool>,
    pub(super) refs: Rc<ParsedFileReferences>,
    pub(super) reads: Rc<crate::v1_compiler_infer_demand_key::DeclarationReads>,
}

impl DeclarationProduct {
    pub(super) fn holds(&self, names: &std::collections::HashSet<String>) -> bool {
        self.observed
            .iter()
            .all(|(name, present)| names.contains(name) == *present)
    }
}

pub(super) type ParsedSources = std::collections::HashMap<String, Rc<ParsedSource>>;

/// The source and compiler are already in the key. Retain token positions
/// and lexemes, and rebuild the line index from those same source bytes.
/// A few paths and spellings repeat tens of thousands of times in a module.
#[derive(serde::Serialize, serde::Deserialize)]
struct TokenProduct {
    spellings: Vec<(String, crate::v1_std_core::TokenShape)>,
    files: Vec<String>,
    tokens: Vec<(usize, usize, i64, i64)>,
    first_comment_at: Option<Rc<crate::std_types::SourceSpan>>,
}

impl TokenProduct {
    fn from_tokens(input: &crate::v1_std_core::ModuleTokens) -> Self {
        let mut spellings = Vec::new();
        let mut files = Vec::new();
        let mut names = std::collections::BTreeMap::new();
        let mut paths = std::collections::HashMap::new();
        let tokens = input
            .tokens
            .iter()
            .map(|t| {
                let spelling = *names.entry((t.text.as_str(), t.shape)).or_insert_with(|| {
                    spellings.push((t.text.clone(), t.shape));
                    spellings.len() - 1
                });
                let file = *paths.entry(t.span.file.as_str()).or_insert_with(|| {
                    files.push(t.span.file.clone());
                    files.len() - 1
                });
                (spelling, file, t.span.start, t.span.end)
            })
            .collect();
        Self {
            spellings,
            files,
            tokens,
            first_comment_at: input.first_comment_at.clone(),
        }
    }

    fn restore(self, source: &SourceFile) -> Result<Rc<compile::FrontendPrepared>, String> {
        let mut tokens = im::Vector::new();
        for (spelling, file, start, end) in self.tokens {
            let (text, shape) = self
                .spellings
                .get(spelling)
                .ok_or("invalid token spelling index")?;
            let file = self.files.get(file).ok_or("invalid token file index")?;
            let span = Rc::new(crate::std_types::SourceSpan {
                file: file.clone(),
                start,
                end,
            });
            tokens.push_back(crate::v1_compiler_tokenize::make_token(
                text.clone(),
                span,
                *shape,
            ));
        }
        Ok(Rc::new(compile::FrontendPrepared {
            input: Rc::new(crate::v1_std_core::ModuleTokens {
                tokens: Rc::new(tokens),
                first_comment_at: self.first_comment_at,
            }),
            newline_index: crate::v1_std_core::build_newline_index(
                source.path.clone(),
                source.content.clone(),
            ),
        }))
    }
}

type Retained = HashMap<String, Rc<HashMap<String, Rc<crate::v1_std_core::Node>>>>;

#[derive(Default)]
pub(super) struct CheckReuse {
    pub previous: Option<super::resolved_program_store::ResolvedProgramRecord>,
    pub inputs: Option<super::resolved_program_store::CheckInputs>,
    started: bool,
}

impl CheckReuse {
    fn inputs(
        parsed: &compile::FrontendAccum,
        files: &ParsedSources,
        options: &CompilePipelineOptions,
    ) -> Option<super::resolved_program_store::CheckInputs> {
        use crate::shared_codec::encode_root;
        use crate::v1_std_core::ParsedModuleItemKind::ModuleItemFunction;
        use sha2::{Digest, Sha256};
        if parsed.module_inputs.len() != parsed.parse_results.len() {
            return None;
        }
        let mut context = Sha256::new();
        context.update(encode_root(&options.program_source_closure));
        let indices = compile::source_indices_by_file(parsed.newline_indices.clone());
        let mut inputs = std::collections::BTreeMap::new();
        for input in parsed.module_inputs.iter() {
            let module = &input.module;
            let file = files.get(&module.span.file)?;
            let full = file.tree().ok()?;
            if !module.params.is_empty() || file.result.error.is_some() {
                return None;
            }
            // A module's items are a projection. The parser's span on a declaration
            // is its opening token. Delimit its text by the next authored item.
            let chars = &file.lines.char_codes;
            let mut selected = module.children.iter().peekable();
            let mut previous = 0;
            // The parser interns the module name after parsing its bodies.
            // The checked module carries the path and spans, never that slot.
            context.update(encode_root(&(
                module.span.clone(),
                module.name.clone(),
                // Local references use the authored owner. Moving whitespace across
                // a dot can preserve both the parsed name and its span.
                crate::v1_std_core::authored_name_at(indices.clone(), module.clone()),
                module.ident_span.clone(),
            )));
            for (i, item) in full.children.iter().enumerate() {
                let start = usize::try_from(item.span.start).ok()?;
                let end = match full.children.get(i + 1) {
                    Some(next) => usize::try_from(next.span.start).ok()?,
                    None => chars.len(),
                };
                if start < previous || end <= start || end > chars.len() {
                    return None;
                }
                previous = end;
                if !selected.peek().is_some_and(|s| Rc::ptr_eq(s, item)) {
                    continue;
                }
                selected.next();
                let key = (module.name.clone(), item.name.clone());
                let mut body = Sha256::new();
                body.update(encode_root(item));
                let mut text = (**chars).clone();
                body.update(encode_root(&text.slice(start..end)));
                let digest = format!("{:x}", body.finalize());
                let signature = if item.module_item_kind == ModuleItemFunction
                    && item.inferred.is_some()
                {
                    let header = crate::v1_std_core::Node {
                        body: None,
                        occurrence_identity: Rc::new(crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic),
                        ..(**item).clone()
                    };
                    format!("{:x}", Sha256::digest(encode_root(&header)))
                } else {
                    context.update(encode_root(&key));
                    context.update(digest.as_bytes());
                    String::new()
                };
                if inputs.insert(key, (signature, digest)).is_some() {
                    return None;
                }
            }
            if selected.next().is_some() {
                return None;
            }
        }
        Some((format!("{:x}", context.finalize()), inputs))
    }

    fn retained(&self, parsed: &compile::FrontendAccum) -> Option<Retained> {
        use crate::v1_std_core::{CompilerDiagnostic, InferredNode};
        let old = self.previous.as_ref()?;
        let (prior_context, prior) = old.checks.as_ref()?;
        let (context, current) = self.inputs.as_ref()?;
        if context != prior_context {
            return None;
        }
        // analyze_item resolves every declared return type before infer_item.
        // Only diagnostics rebuilt independently of the retained bodies may
        // be absent from their emissions.
        let mut returns = std::collections::HashSet::new();
        for input in parsed.module_inputs.iter() {
            for item in input.module.children.iter() {
                if let Some(InferredNode::Resolved { node }) = item.inferred.as_deref() {
                    returns.insert((&node.span.file, node.span.start, node.span.end));
                }
            }
        }
        for d in old.graph.diagnostics.iter() {
            match d.diagnostic.as_ref() {
                CompilerDiagnostic::DeclarationRealizationProfile { .. } => {}
                CompilerDiagnostic::UnlistedImportUse { span, .. }
                    if returns.contains(&(&span.file, span.start, span.end)) => {}
                _ => return None,
            }
        }
        let mut invalid = std::collections::HashSet::new();
        let mut visibility = std::collections::HashSet::new();
        for (key, (header, body)) in current {
            match prior.get(key) {
                Some((other, _)) if other != header => return None,
                Some((_, digest)) if digest == body => continue,
                None => {
                    visibility.insert(key.1.as_str());
                }
                _ => {}
            }
            invalid.insert(key.clone());
        }
        for key in prior.keys().filter(|k| !current.contains_key(*k)) {
            visibility.insert(key.1.as_str());
            invalid.insert(key.clone());
        }
        let mut kept = Retained::new();
        let mut readers = std::collections::HashMap::<_, Vec<_>>::new();
        let mut count = 0;
        for module in old.graph.modules.iter() {
            let owner = module.func_env.name.clone();
            let mut items = HashMap::new();
            for item in module.items.iter() {
                let key = (owner.clone(), item.name.clone());
                if !prior.contains_key(&key)
                    || item.is_self_recursive
                    || items.insert(item.name.clone(), item.clone()).is_some()
                {
                    return None;
                }
                count += 1;
                if invalid.is_empty() || invalid.contains(&key) {
                    continue;
                }
                // A newly visible or removed declaration can change a formerly
                // negative lookup. Spelling is a veto, never a reuse identity.
                if !visibility.is_empty()
                    && v1_compiler_infer::realization_read_names(
                        item.clone(),
                        old.source_indices.clone(),
                    )
                    .iter()
                    .any(|name| visibility.contains(name.as_str()))
                {
                    invalid.insert(key);
                    continue;
                }
                super::declaration_index::for_each_node(item, &mut |node| {
                    for target in
                        crate::v1_compiler_infer_demand_key::checked_reads(node.clone()).iter()
                    {
                        if let Some(member) = &target.decl_name {
                            readers
                                .entry((target.module_path.clone(), member.clone()))
                                .or_default()
                                .push(key.clone());
                        }
                    }
                });
            }
            if kept.insert(owner, Rc::new(items)).is_some() {
                return None;
            }
        }
        if count != prior.len() {
            return None;
        }
        let mut pending: Vec<_> = invalid.iter().cloned().collect();
        while let Some(name) = pending.pop() {
            if let Some(deps) = readers.remove(&name) {
                for reader in deps {
                    if invalid.insert(reader.clone()) {
                        pending.push(reader);
                    }
                }
            }
        }
        if !invalid.is_empty() {
            for (owner, member) in invalid {
                if let Some(items) = kept.get_mut(&owner) {
                    Rc::make_mut(items).remove(&member);
                }
            }
        }
        Some(kept)
    }
}

pub(super) struct BatchFrontend {
    files: ParsedSources,
    symbols: Rc<crate::v1_std_core::InternTable>,
    occurrences: compile::OccurrenceIdAllocator,
}

impl Default for BatchFrontend {
    fn default() -> Self {
        Self {
            files: Default::default(),
            symbols: crate::v1_std_core::empty_intern_table(),
            occurrences: crate::std_occurrence_identity::occurrence_id_allocator_initial(),
        }
    }
}

impl BatchFrontend {
    /// Compare the admitted headers to the actual settled graph, including
    /// omissions made after acquisition. Headers never supply a missing body.
    pub(super) fn record_omissions(
        &self,
        entry: &mut super::demand_acquire::ResolvedEntry,
        operation_owner: impl Fn(&str) -> Result<Option<String>, String>,
    ) -> Result<(), String> {
        use crate::v1_compiler_infer_demand_key as demand;
        let si = &entry.source_indices;
        // Only a witness frame can turn a missing OperationRef into a
        // verdict. Establish negatives from authored paths at acquisition,
        // while reads are still tracked. Never probe a computed path at run time.
        let frames =
            entry.graph.modules.iter().any(|module| {
                module.func_env.name == crate::v1_interpreter::WITNESS_EVALUATION_MODULE
            });
        let mut absent = std::collections::BTreeSet::new();
        let mut present = std::collections::HashSet::new();
        for module in entry.graph.modules.iter() {
            for item in module.items.iter() {
                present.insert((item.span.file.as_str(), item.span.start));
                if frames {
                    for op in demand::operation_reads(item.clone(), si.clone()).iter() {
                        if !si.contains_key(op.path.as_str())
                            && !absent.contains(&op.path)
                            && operation_owner(&op.path)?.is_none()
                        {
                            absent.insert(op.path.clone());
                        }
                    }
                }
            }
        }
        entry.omitted.absent_operation_files = Some(absent);
        for source in &entry.sources {
            let parsed = self
                .files
                .get(&source.path)
                .ok_or_else(|| format!("no parsed headers for {}", source.path))?;
            let tree = parsed.tree()?;
            for item in tree.children.iter() {
                if present.contains(&(item.span.file.as_str(), item.span.start)) {
                    continue;
                }
                for key in
                    demand::wire_candidate_keys(tree.name.clone(), item.clone(), si.clone()).iter()
                {
                    entry.omitted.wire.insert(
                        (key.module_path.clone(), key.decl_name.clone()),
                        item.span.clone(),
                    );
                }
                for key in demand::service_operation_keys(item.clone(), si.clone()).iter() {
                    entry
                        .omitted
                        .operations
                        .entry(item.span.file.clone())
                        .or_default()
                        .insert(key.name.clone(), key.span.clone());
                }
            }
        }
        Ok(())
    }

    fn held_parse(&self, source: &Rc<SourceFile>) -> Option<Rc<ParsedSource>> {
        self.files
            .get(&source.path)
            .filter(|row| Rc::ptr_eq(source, &row.source) || source.content == row.source.content)
            .cloned()
    }

    pub(super) fn parse(&mut self, source: &Rc<SourceFile>) -> Rc<ParsedSource> {
        if let Some(row) = self.held_parse(source) {
            return row;
        }
        let parsed = compile::parse_frontend_files(
            Rc::new(im::vector![source.clone()]),
            self.symbols.clone(),
            self.occurrences,
        );
        self.retain_parse(source, parsed)
    }

    /// Stop before pre_intern_tokens. That fold and the parser must use
    /// this graph's live symbol table and occurrence allocator on every hit.
    pub(super) fn parse_from_store(
        &mut self,
        source: &Rc<SourceFile>,
        key: &[u8; 32],
        store: &mut super::resolved_program_store::PreparationStore,
    ) -> Result<Rc<ParsedSource>, String> {
        if let Some(row) = self.held_parse(source) {
            return Ok(row);
        }
        let env = crate::extdeps_languages_dag_syntax::dag_parse_environment();
        let mut fresh = None;
        let stored = store.serve(
            key,
            "tokenize",
            &im::Vector::new(),
            |_: &TokenProduct| true,
            || {
                let prepared = compile::prepare_frontend_file(source.clone(), env.clone());
                let product = TokenProduct::from_tokens(&prepared.input);
                fresh = Some(prepared);
                Ok::<_, String>(product)
            },
        )?;
        let prepared = match fresh {
            Some(prepared) => prepared,
            None => stored.restore(source)?,
        };
        let symbols = crate::v1_std_core::pre_intern_tokens(
            prepared.input.tokens.clone(),
            self.symbols.clone(),
        );
        let acc = compile::initial_frontend_accum(symbols.clone(), self.occurrences);
        let parsed = compile::parse_prepared_file(acc, prepared, symbols, env);
        Ok(self.retain_parse(source, parsed))
    }

    fn retain_parse(
        &mut self,
        source: &Rc<SourceFile>,
        parsed: Rc<compile::FrontendAccum>,
    ) -> Rc<ParsedSource> {
        self.symbols = parsed.intern_table.clone();
        self.occurrences = parsed.occurrence_allocator.clone();
        let row = Rc::new(ParsedSource {
            source: source.clone(),
            result: parsed.parse_results[0].clone(),
            module: parsed.module_inputs.front().cloned(),
            lines: parsed.newline_indices[0].clone(),
            references: Default::default(),
        });
        #[cfg(feature = "interp_test_witness")]
        if let Some(tree) = row.result.module.as_ref() {
            super::demand_acquire::observe_items("parsed", tree, &tree.children);
        }
        self.files.insert(source.path.clone(), row.clone());
        row
    }

    #[cfg(test)]
    pub(super) fn compile(
        &mut self,
        sources: &[Rc<SourceFile>],
        options: Rc<CompilePipelineOptions>,
    ) -> Rc<ResolvedPipelineResult> {
        for source in sources {
            self.parse(source);
        }
        self.compile_reusing(sources, options, &self.files, None)
    }

    pub(super) fn compile_reusing(
        &self,
        sources: &[Rc<SourceFile>],
        options: Rc<CompilePipelineOptions>,
        syntax: &ParsedSources,
        mut reuse: Option<&mut CheckReuse>,
    ) -> Rc<ResolvedPipelineResult> {
        crate::v1_rt::trace_mark("compile.frontend.begin".to_string());
        let rows = sources.iter().map(|s| &syntax[&s.path]);
        let parsed = compile::FrontendAccum {
            parse_results: Rc::new(rows.clone().map(|r| r.result.clone()).collect()),
            module_inputs: Rc::new(rows.clone().filter_map(|r| r.module.clone()).collect()),
            newline_indices: Rc::new(rows.map(|r| r.lines.clone()).collect()),
            intern_table: self.symbols.clone(),
            occurrence_allocator: self.occurrences.clone(),
        };
        let mut checked = Retained::new();
        let mut unchanged = None;
        if let Some(state) = reuse.as_deref_mut() {
            // A retry acquired new evidence from an earlier check. Until those
            // reads are stored, only a single settled round supplies checks.
            state.inputs = if std::mem::replace(&mut state.started, true) {
                None
            } else {
                CheckReuse::inputs(&parsed, &self.files, &options)
            };
            if state.inputs.is_some()
                && state
                    .previous
                    .as_ref()
                    .is_some_and(|p| p.checks == state.inputs)
            {
                unchanged = state.previous.take().map(|p| p.graph);
            } else {
                checked = state.retained(&parsed).unwrap_or_default();
                state.previous = None;
            }
        }
        let mut parsed = parsed;
        // Import-free modules have no consumers of export sets. Resolve the
        // new headers, validate the current occurrence transport, and restore
        // the selected inputs before building the symbol index.
        let mut projected = std::collections::HashMap::new();
        if unchanged.is_some() || !checked.is_empty() {
            for input in Rc::make_mut(&mut parsed.module_inputs).iter_mut() {
                let module = &input.module;
                if unchanged.is_some() {
                    Rc::make_mut(&mut Rc::make_mut(input).module).children = Default::default();
                } else if let Some(held) = checked.get(&module.name) {
                    let mut fresh = (**module).clone();
                    Rc::make_mut(&mut fresh.children).retain(|item| !held.contains_key(&item.name));
                    projected.insert(module.name.clone(), module.clone());
                    Rc::make_mut(input).module = Rc::new(fresh);
                }
            }
        }
        #[cfg(feature = "interp_test_witness")]
        for input in parsed.module_inputs.iter() {
            super::demand_acquire::observe_items("resolve", &input.module, &input.module.children);
        }
        use super::pre_entry_phase::{timed, PhaseScale};
        let mut front = timed("closure_resolve", PhaseScale::Closure, || {
            compile::front_end_from_parsed(Rc::new(parsed))
        });
        #[cfg(feature = "interp_test_witness")]
        if let Some(graph) = front.graph.as_ref() {
            for m in graph.modules.iter() {
                super::demand_acquire::observe_items("resolved", &m.module, &m.module.children);
            }
        }
        if let Some(graph) = unchanged {
            if front.graph.is_none() || !front.diagnostics.is_empty() {
                return timed("closure_typecheck", PhaseScale::Closure, || {
                    compile::compile_frontend_with_options(front, options)
                });
            }
            crate::v1_rt::trace_mark("compile.frontend.done".to_string());
            #[cfg(feature = "interp_test_witness")]
            super::demand_acquire::observe_graph("reuse", &graph);
            return Rc::new(ResolvedPipelineResult {
                declarations: None,
                diagnostics: graph.diagnostics.clone(),
                graph: Some(graph),
                provider_demands: Default::default(),
                source_indices: front.source_indices.clone(),
                complexity: crate::v1_compiler_complexity::empty_complexity_report(),
                ownership: Default::default(),
                newline_indices: front.newline_indices.clone(),
            });
        }
        if !projected.is_empty() {
            if let Some(graph) = Rc::make_mut(&mut front).graph.as_mut() {
                for module in Rc::make_mut(&mut Rc::make_mut(graph).modules).iter_mut() {
                    if let Some(current) = projected.remove(&module.module.name) {
                        Rc::make_mut(module).module = current;
                    }
                }
            }
        }
        let checked = Rc::new(checked);
        let result = timed("closure_typecheck", PhaseScale::Closure, || {
            compile::compile_frontend_reusing(front, options, checked.clone())
        });
        if let Some(state) = reuse {
            if !result.provider_demands.is_empty() {
                state.inputs = None;
            }
        }
        #[cfg(feature = "interp_test_witness")]
        if let Some(graph) = result.graph.as_ref() {
            for m in graph.modules.iter() {
                let retained = checked.get(&m.func_env.name);
                for item in m.items.iter() {
                    let reused = retained
                        .and_then(|items| items.get(&item.name))
                        .is_some_and(|old| Rc::ptr_eq(old, item));
                    super::demand_acquire::observe_load(
                        if reused { "reuse" } else { "typed" },
                        &format!("{}.{}", m.func_env.name, item.name),
                    );
                }
            }
        }
        result
    }
}

/// THE SAME LOOP FOR THE `.dag` COMPILE PIPELINE (emit-check, the hermetic fixture). The builder
/// supplies its pool as two answers: whether it holds a module path, and that module's own closure.
/// A refusal is not a second channel: its `GeneratedProviderUnavailable` diagnostics join the
/// result's diagnostics, so each surface reports it exactly as it reports any blocking diagnostic.
/// A hermetic fixture's pool is empty (its manifest is its whole closure), so a demand outside the
/// manifest refuses there rather than reaching into the tree.
pub(crate) fn compile_to_provider_fixed_point(
    sources: Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    pool: &dyn Fn(&str) -> PoolAnswer,
    closure_of: &dyn Fn(
        &str,
    )
        -> Result<Vec<Rc<crate::v1_compiler_compile::SourceFile>>, ClosureOfError>,
) -> Result<Rc<crate::v1_compiler_compile::ResolvedPipelineResult>, String> {
    compile_in_closed_pool(
        sources,
        compile::default_compile_pipeline_options(),
        pool,
        closure_of,
    )
    .map(|(_, resolved)| resolved)
    .map_err(ResolveFailure::into_message)
}

pub(super) fn compile_in_closed_pool(
    sources: Vec<Rc<SourceFile>>,
    options: Rc<CompilePipelineOptions>,
    pool: &dyn Fn(&str) -> PoolAnswer,
    closure_of: &dyn Fn(&str) -> Result<Vec<Rc<SourceFile>>, ClosureOfError>,
) -> Result<(Vec<Rc<SourceFile>>, Rc<ResolvedPipelineResult>), ResolveFailure> {
    compile_to_provider_fixed_point_with(
        sources,
        |sources| {
            compile::compile_to_resolved_with_options(
                Rc::new(sources.iter().cloned().collect()),
                options.clone(),
            )
        },
        |_, _| Ok(None),
        pool,
        closure_of,
        &|outside, _sources| {
            Err(format!(
                "generated providers {outside:?} are outside a pool this builder holds whole"
            )
            .into())
        },
    )
}

/// What a builder does with providers its pool holds but its index does not: it rebuilds the whole
/// ordered source list with those modules acquired, or refuses. The loop never guesses the order.
pub(crate) type OutsideIndexRebuild<'a> =
    &'a dyn Fn(
        &[String],
        &[Rc<crate::v1_compiler_compile::SourceFile>],
    ) -> Result<Vec<Rc<crate::v1_compiler_compile::SourceFile>>, ResolveFailure>;

/// THE LOOP, WITH THE CALLER'S COMPILE OPTIONS AND ITS OWN ANSWER FOR A PROVIDER OUTSIDE ITS INDEX.
/// Every iteration is a complete `.dag` compile over a closure that only grows; the result returned
/// is the last iteration's, so the settled closure is resolved once and emission starts from it.
pub(crate) fn compile_to_provider_fixed_point_with(
    sources: Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    mut resolve: impl FnMut(&[Rc<SourceFile>]) -> Rc<ResolvedPipelineResult>,
    mut extend_scoped: impl FnMut(
        &ProviderDemands,
        &compile::ResolvedGraph,
    ) -> Result<Option<Vec<Rc<SourceFile>>>, ResolveFailure>,
    pool: &dyn Fn(&str) -> PoolAnswer,
    closure_of: &dyn Fn(
        &str,
    )
        -> Result<Vec<Rc<crate::v1_compiler_compile::SourceFile>>, ClosureOfError>,
    outside_index: OutsideIndexRebuild,
) -> Result<
    (
        Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
        Rc<crate::v1_compiler_compile::ResolvedPipelineResult>,
    ),
    ResolveFailure,
> {
    let mut sources = sources;
    loop {
        let shadow = super::materialization_shadow::begin(&sources)?;
        let resolved = resolve(&sources);
        if let Some(shadow) = shadow {
            super::materialization_shadow::observe(
                shadow,
                &sources,
                &resolved.newline_indices,
                std::io::stderr().lock(),
            )?;
        }
        let graph = match resolved.graph.clone() {
            Some(graph) => graph,
            None => return Ok((sources, resolved)),
        };
        if let Some(extended) = extend_scoped(&resolved.provider_demands, &graph)? {
            sources = extended;
            continue;
        }
        let refused = |diagnostics: Rc<im::Vector<Rc<ErrorNode>>>| {
            let mut all = (*resolved.diagnostics).clone();
            all.extend(diagnostics.iter().cloned());
            Rc::new(crate::v1_compiler_compile::ResolvedPipelineResult {
                diagnostics: Rc::new(all),
                ..(*resolved).clone()
            })
        };
        match judge_closure(
            &resolved.provider_demands,
            graph.modules.clone(),
            resolved.diagnostics.clone(),
            resolved.source_indices.clone(),
            pool,
        ) {
            ClosureProviderStep::Complete => return Ok((sources, resolved)),
            ClosureProviderStep::Refused(diagnostics) => {
                return Ok((sources, refused(diagnostics)))
            }
            ClosureProviderStep::Acquire(modules) => {
                let typed_refusal =
                    match extend_with_acquired(sources.clone(), &modules, closure_of)? {
                        Extension::Extended(extended) => {
                            sources = extended;
                            continue;
                        }
                        Extension::Stalled => stalled(&resolved.provider_demands, &modules),
                        Extension::OutsideIndex(outside) => {
                            sources = outside_index(&outside, &sources)?;
                            continue;
                        }
                        Extension::Unreadable(failed) => unreadable(
                            &resolved.provider_demands,
                            graph.modules.clone(),
                            resolved.diagnostics.clone(),
                            resolved.source_indices.clone(),
                            &failed,
                            pool,
                        ),
                    };
                match typed_refusal {
                    ClosureProviderStep::Refused(diagnostics) => {
                        return Ok((sources, refused(diagnostics)))
                    }
                    _ => unreachable!("a stalled or unreadable acquisition always refuses"),
                }
            }
        }
    }
}

/// WHY A PROVIDER'S CLOSURE COULD NOT JOIN. A read failure is the model's ModuleUnreadable, decided by
/// re-judging the closure with that module answered Unreadable; anything else is an ordinary closure
/// failure (the provider's own imports did not resolve), loud and located like any other.
#[derive(Debug)]
pub(crate) enum ClosureOfError {
    Unreadable,
    /// The pool holds the module but this index's acquired closure does not (the demand-acquired
    /// path): the builder rebuilds its closure with it rather than reading it here.
    OutsideIndex,
    Closure(String),
}

/// What one acquisition step produced.
pub(crate) enum Extension {
    Extended(Vec<Rc<crate::v1_compiler_compile::SourceFile>>),
    /// The pools' closures added nothing: the model's AcquisitionMadeNoProgress ([`stalled`]).
    Stalled,
    /// This module's source could not be read: the model's ModuleUnreadable ([`unreadable`]).
    Unreadable(String),
    /// These modules are in the pool but outside the builder's index; the builder rebuilds.
    OutsideIndex(Vec<String>),
}

/// ONE ACQUISITION STEP FOR EVERY BUILDER: each acquired module's own closure joins the sources,
/// deduplicated by path. Neither an empty extension nor a read failure is decided here: both are
/// returned typed and refused through the model, never looped on and never rendered as prose.
pub(crate) fn extend_with_acquired(
    sources: Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    modules: &[String],
    closure_of: &dyn Fn(
        &str,
    )
        -> Result<Vec<Rc<crate::v1_compiler_compile::SourceFile>>, ClosureOfError>,
) -> Result<Extension, String> {
    let mut sources = sources;
    let before = sources.len();
    let mut outside: Vec<String> = Vec::new();
    for module in modules {
        let closure = match closure_of(module) {
            Ok(closure) => closure,
            Err(ClosureOfError::Unreadable) => return Ok(Extension::Unreadable(module.clone())),
            Err(ClosureOfError::OutsideIndex) => {
                outside.push(module.clone());
                continue;
            }
            Err(ClosureOfError::Closure(cause)) => return Err(cause),
        };
        for s in closure {
            if !sources.iter().any(|x| x.path == s.path) {
                sources.push(s);
            }
        }
    }
    if !outside.is_empty() {
        return Ok(Extension::OutsideIndex(outside));
    }
    Ok(if sources.len() == before {
        Extension::Stalled
    } else {
        Extension::Extended(sources)
    })
}

/// The model's refusal for a provider whose source the pool named but could not read: the same
/// closure judged again through the builder's own pool, with only the failed module's answer replaced
/// by Unreadable. Every other demanded module keeps the answer its pool gives -- a readable provider
/// beside the failed one is never reported absent.
pub(crate) fn unreadable(
    demands: &ProviderDemands,
    modules: Rc<im::Vector<Rc<TypedModule>>>,
    diagnostics: Rc<im::Vector<Rc<ErrorNode>>>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    failed: &str,
    pool: &dyn Fn(&str) -> PoolAnswer,
) -> ClosureProviderStep {
    judge_closure(demands, modules, diagnostics, source_indices, &|m: &str| {
        if m == failed {
            PoolAnswer::Unreadable
        } else {
            pool(m)
        }
    })
}

/// SUPPLIED DEMANDS THROUGH EACH REAL ADAPTER (operator ruling on PR 1). No producer emits a demand
/// yet, so each test supplies one at this file's interface -- `judge_closure`, `stalled` and
/// `extend_with_acquired` -- over a closure the surface really compiled and the pool it really
/// answers from. The inhabitance claim that a real producer emits this shape lands with the
/// host-text crossing that produces it (PR 2).
#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::std_decl_ref::{DeclField, DeclarationRef};
    use crate::std_generated_provider::{GeneratedProviderCause, GeneratedProviderSite};
    use crate::v1_compiler_compile::{ResolvedPipelineResult, SourceFile};
    use crate::v1_std_core::CompilerDiagnostic;

    #[test]
    fn preparation_preserves_spans_comments_and_token_shapes() {
        let source = Rc::new(SourceFile {
            path: "fx/unicode.dag".into(),
            content: "module fx.unicode\n// π\nfn x() -> String { \"λ\\n\" }\n".into(),
        });
        let original = compile::prepare_frontend_file(
            source.clone(),
            crate::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let bytes = serde_json::to_vec(&TokenProduct::from_tokens(&original.input)).unwrap();
        let product: TokenProduct = serde_json::from_slice(&bytes).unwrap();
        assert_eq!(original, product.restore(&source).unwrap());
    }

    #[test]
    fn batch_parses_shared_files_once_and_resolves_only_the_current_sources() {
        let file = |name: &str, body: &str| {
            Rc::new(SourceFile {
                path: format!("{name}.dag"),
                content: format!("module fx.{name}\n\n{body}\n"),
            })
        };
        let shared = file("shared", "fn shared_value() -> Int { 1 }");
        let broken = file("broken", "fn broken(");
        let mut batch = BatchFrontend::default();
        let options = compile::default_compile_pipeline_options();
        let first = batch.compile(&[broken, shared.clone()], options.clone());
        assert!(first
            .diagnostics
            .iter()
            .any(|d| crate::v1_std_core::is_error_diagnostic(d.diagnostic.clone())));
        let parsed = batch.files[&shared.path].result.clone();

        let entry = file(
            "entry",
            "import fx.shared { shared_value }\nfn entry() -> Int { shared_value() }",
        );
        let sources = [shared.clone(), entry];
        let next = batch.compile(&sources, options.clone());
        assert!(Rc::ptr_eq(&parsed, &batch.files[&shared.path].result));
        assert_eq!(
            next.graph.as_ref().expect("entry resolves").modules.len(),
            2
        );
        assert!(!next.source_indices.contains_key("broken.dag"));
        let cold = compile::compile_to_resolved(Rc::new(sources.iter().cloned().collect()));
        assert_eq!(next.diagnostics, cold.diagnostics);

        let rewrite = file("shared", "fn shared_value() -> Int { \"wrong\" }");
        let changed = batch.compile(&[rewrite], options);
        assert!(!Rc::ptr_eq(&parsed, &batch.files[&shared.path].result));
        assert!(changed
            .diagnostics
            .iter()
            .any(|d| crate::v1_std_core::is_error_diagnostic(d.diagnostic.clone())));
    }

    #[test]
    fn a_snapshot_reclassifies_only_when_a_consulted_module_name_changes() {
        let source = Rc::new(SourceFile {
            path: "probe.dag".into(),
            content: "module probe\nfn pick() -> Int { late.value }\n".into(),
        });
        let parsed = BatchFrontend::default().parse(&source);
        let mut names = std::collections::HashSet::from(["probe".to_string()]);
        let initial = parsed.references("probe", &names).unwrap();
        assert!(initial.positions.dotted_heads.contains("late"));
        names.insert("first".into());
        assert!(Rc::ptr_eq(
            &initial,
            &parsed.references("probe", &names).unwrap()
        ));
        names.insert("late".into());
        let expanded = parsed.references("probe", &names).unwrap();
        assert!(!expanded.positions.dotted_heads.contains("late"));
        // The same snapshot can be used for another entry with a smaller module set.
        names.remove("late");
        assert!(parsed
            .references("probe", &names)
            .unwrap()
            .positions
            .dotted_heads
            .contains("late"));
    }

    pub(in crate::cli_run) fn supplied(module_path: &str, decl_name: &str) -> ProviderDemands {
        let site = Rc::new(GeneratedProviderSite {
            cause: GeneratedProviderCause::GeneratedConversionRoute,
            at: crate::v1_std_core::no_span(),
            occurrence: None,
        });
        let demand = crate::std_generated_provider::generated_provider_demand(
            Rc::new(DeclarationRef {
                module_path: module_path.to_string(),
                decl_name: decl_name.to_string(),
                field: Rc::new(DeclField::WholeDeclaration),
            }),
            site,
        );
        Rc::new(im::vector![demand])
    }

    fn extended_sources(e: Extension) -> Vec<Rc<SourceFile>> {
        match e {
            Extension::Extended(sources) => sources,
            Extension::Stalled => panic!("expected an extension, got Stalled"),
            Extension::Unreadable(m) => panic!("expected an extension, got Unreadable({m})"),
            Extension::OutsideIndex(m) => panic!("expected an extension, got OutsideIndex({m:?})"),
        }
    }

    fn refused_classes(step: &ClosureProviderStep) -> Vec<String> {
        match step {
            ClosureProviderStep::Refused(diagnostics) => diagnostics
                .iter()
                .map(|d| match d.diagnostic.as_ref() {
                    CompilerDiagnostic::GeneratedProviderUnavailable { cause, .. } => {
                        format!("GeneratedProviderUnavailable/{cause:?}")
                    }
                    other => format!("{other:?}"),
                })
                .collect(),
            _ => Vec::new(),
        }
    }

    fn judge(
        demand: &ProviderDemands,
        resolved: &ResolvedPipelineResult,
        pool: &dyn Fn(&str) -> PoolAnswer,
    ) -> ClosureProviderStep {
        let graph = resolved.graph.clone().expect("the closure compiles");
        judge_closure(
            demand,
            graph.modules.clone(),
            resolved.diagnostics.clone(),
            resolved.source_indices.clone(),
            pool,
        )
    }

    fn compile(sources: &[Rc<SourceFile>]) -> Rc<ResolvedPipelineResult> {
        crate::v1_compiler_compile::compile_to_resolved(Rc::new(sources.to_vec().into()))
    }

    fn emit_check_sources(fixture: &str, pool: &HashMap<String, String>) -> Vec<Rc<SourceFile>> {
        super::super::resolve_virtual_source_with_imports(
            super::super::emit_host::FIXTURE_SOURCE_PATH,
            fixture,
            pool,
        )
        .expect("fixture closure")
    }

    /// Emit-check surface: the witness-root module index is the pool. A carrier-only closure has no
    /// demand and no std.coercion; a supplied route demand acquires exactly that module, then
    /// reaches the fixed point; a declaration the module does not have refuses as DeclarationAbsent.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn emit_check_pool_acquires_the_demanded_module_then_reaches_the_fixed_point() {
        let pool = super::super::build_module_path_index_from_witness_roots();
        let answer = |m: &str| super::super::emit_host::fixture_pool_answer(m, &pool);
        let sources = emit_check_sources("module test.fixture.generated_provider_carrier_only\n\nimport std.algebra { FreeMonoid }\nimport std.types { Char }\n\nfn keep(xs: FreeMonoid<Char>) -> FreeMonoid<Char> { xs }\n", &pool);
        let resolved = compile(&sources);
        assert!(
            resolved.provider_demands.is_empty(),
            "a FreeMonoid<Char> carrier demanded a provider"
        );
        assert!(!sources
            .iter()
            .any(|s| s.path.ends_with("dag/std/coercion.dag")));
        let demand = supplied("std.coercion", "unicode_scalar_unfold");
        let modules = match judge(&demand, &resolved, &answer) {
            ClosureProviderStep::Acquire(m) => m,
            other => panic!(
                "expected Acquire, got refused={:?}",
                refused_classes(&other)
            ),
        };
        assert_eq!(modules, vec!["std.coercion".to_string()]);
        let extended = extend_with_acquired(sources, &modules, &|m: &str| {
            super::super::emit_host::fixture_pool_closure_of(m, &pool)
        })
        .expect("the provider's closure loads");
        let again = compile(&extended_sources(extended));
        assert!(matches!(
            judge(&demand, &again, &answer),
            ClosureProviderStep::Complete
        ));
        assert_eq!(
            refused_classes(&judge(
                &supplied("std.coercion", "no_such_declaration"),
                &again,
                &answer
            )),
            vec!["GeneratedProviderUnavailable/UnavailableDeclarationAbsent".to_string()]
        );
    }

    /// The emit-check pool's typed answers: a module the index names at a file that cannot be read
    /// refuses as ModuleUnreadable, never as absent and never by acquiring.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn emit_check_pool_reports_an_unreadable_provider_as_unreadable() {
        let mut pool = super::super::build_module_path_index_from_witness_roots();
        pool.insert(
            "test.fixture.generated_provider_unreadable".to_string(),
            "dag/test/fixture/generated_provider_unreadable_does_not_exist.dag".to_string(),
        );
        let resolved = compile(&emit_check_sources(
            "module test.fixture.generated_provider_plain\n\nfn one() -> Int { 1 }\n",
            &pool,
        ));
        assert_eq!(
            refused_classes(&judge(
                &supplied("test.fixture.generated_provider_unreadable", "anything"),
                &resolved,
                &|m: &str| super::super::emit_host::fixture_pool_answer(m, &pool)
            )),
            vec!["GeneratedProviderUnavailable/UnavailableModuleUnreadable".to_string()]
        );
    }

    /// Hermetic fixture surface: the pool is empty, so a demand outside the manifest refuses as
    /// ModuleAbsent; a demanded declaration that is in the manifest but refused (a blocking
    /// diagnostic located inside it) refuses as DeclarationRefused, read from the closure's own
    /// diagnostics.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn hermetic_fixture_refuses_absent_and_refused_providers_by_their_own_causes() {
        let lacks = |_: &str| PoolAnswer::Lacks;
        let files = vec![Rc::new(SourceFile {
            path: "hermetic.dag".to_string(),
            content: "module test.fixture.hermetic_provider\n\nfn one() -> Int { 1 }\n\nfn broken() -> Int { \"not an int\" }\n".to_string(),
        })];
        let resolved = compile(&files);
        assert_eq!(
            refused_classes(&judge(
                &supplied("std.coercion", "unicode_scalar_unfold"),
                &resolved,
                &lacks
            )),
            vec!["GeneratedProviderUnavailable/UnavailableModuleAbsent".to_string()]
        );
        assert_eq!(
            refused_classes(&judge(
                &supplied("test.fixture.hermetic_provider", "broken"),
                &resolved,
                &lacks
            )),
            vec!["GeneratedProviderUnavailable/UnavailableDeclarationRefused".to_string()]
        );
        assert!(matches!(
            judge(
                &supplied("test.fixture.hermetic_provider", "one"),
                &resolved,
                &lacks
            ),
            ClosureProviderStep::Complete
        ));
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn entry_resolve_pool_acquires_the_demanded_module_and_a_stalled_extension_refuses_typed() {
        let index = super::super::entry_resolve::try_process_shared_index(
            &super::super::default_source_roots(),
        )
        .expect("shared index");
        let entry_path = super::super::process_workspace_root().join("dag/std/optional.dag");
        let entry = entry_path.to_str().expect("utf-8 path");
        let sources = super::super::entry_resolve::load_sources_for_entry_with_pool(&index, entry)
            .expect("entry closure");
        assert!(!sources
            .iter()
            .any(|s| s.path.ends_with("dag/std/coercion.dag")));
        let (graph, si) = super::super::entry_resolve::resolve_entry_with_index(&index, entry)
            .expect("entry resolves");
        let demand = supplied("std.coercion", "unicode_scalar_unfold");
        let holds = |m: &str| {
            if index.source_files.contains_key(m) {
                PoolAnswer::Holds
            } else {
                PoolAnswer::Lacks
            }
        };
        let modules = match judge_closure(
            &demand,
            graph.modules.clone(),
            graph.diagnostics.clone(),
            si.clone(),
            &holds,
        ) {
            ClosureProviderStep::Acquire(m) => m,
            other => panic!(
                "expected Acquire, got refused={:?}",
                refused_classes(&other)
            ),
        };
        assert_eq!(modules, vec!["std.coercion".to_string()]);
        let closure_of = |m: &str| super::super::entry_resolve::provider_closure_of(&index, m);
        let extended = extended_sources(
            extend_with_acquired(sources, &modules, &closure_of)
                .expect("the provider's closure loads"),
        );
        assert!(extended
            .iter()
            .any(|s| s.path.ends_with("dag/std/coercion.dag")));
        assert!(matches!(
            extend_with_acquired(extended, &modules, &closure_of)
                .expect("the provider's closure loads"),
            Extension::Stalled
        ));
        assert_eq!(
            refused_classes(&stalled(&demand, &modules)),
            vec!["GeneratedProviderUnavailable/AcquisitionMadeNoProgress".to_string()]
        );
    }

    /// Provider already in the closure: the fixed point holds on the first pass and nothing is
    /// acquired. A chained demand on the next round acquires only the newly missing module.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn a_present_provider_acquires_nothing_and_a_chained_demand_acquires_only_its_own_module() {
        let pool = super::super::build_module_path_index_from_witness_roots();
        let answer = |m: &str| super::super::emit_host::fixture_pool_answer(m, &pool);
        let resolved = compile(&emit_check_sources("module test.fixture.generated_provider_present\n\nimport std.coercion { unicode_scalar_unfold }\n\nfn one() -> Int { 1 }\n", &pool));
        assert!(matches!(
            judge(
                &supplied("std.coercion", "unicode_scalar_unfold"),
                &resolved,
                &answer
            ),
            ClosureProviderStep::Complete
        ));
        let mut chained = (*supplied("std.coercion", "unicode_scalar_unfold")).clone();
        chained.extend(supplied("std.graph", "CallGraph").iter().cloned());
        match judge(&Rc::new(chained), &resolved, &answer) {
            ClosureProviderStep::Acquire(modules) => {
                assert_eq!(modules, vec!["std.graph".to_string()])
            }
            other => panic!(
                "expected Acquire, got refused={:?}",
                refused_classes(&other)
            ),
        }
    }

    /// STRUCTURAL CENSUS OF THE EMISSIONS CARRIER (review finding 2, the structural half; PR 2's
    /// crossing is the nonempty-transport half). Over the parsed `src/v1/04_infer.dag`:
    /// an `InferEmissions` record literal appears only inside its authority functions, and a
    /// `.diagnostics` / `.provider_demands` read off an emissions value appears only there and at
    /// `typecheck_module_reusing`'s stage-boundary finalization. Construction is identified exactly, by the
    /// literal's type name. Projection is identified SYNTACTICALLY -- a field read whose base is a
    /// `.emissions` field or a local whose name ends in `emissions` -- so a projection through a
    /// differently-named local escapes it; the next rung is the same reader over the typed graph,
    /// keyed on the base's inferred type. Runs in the required unit run: it parses one file.
    #[test]
    fn emissions_are_built_and_projected_only_at_their_named_sites() {
        use crate::v1_std_core::{ExprData, Node};
        const AUTHORITY: &[&str] = &[
            "infer_emissions_empty",
            "infer_emissions_of_diagnostics",
            "infer_emissions_of_provider_demand",
            "infer_emissions_concat",
            "infer_emissions_filter_diagnostics",
            "infer_emissions_concat_all",
        ];
        const FINALIZATION: &str = "typecheck_module_reusing";
        let path = "src/v1/04_infer.dag";
        let content = std::fs::read_to_string(super::super::process_workspace_root().join(path))
            .expect("04_infer.dag is readable");
        let (artifact, nl) = super::super::pool_acquire::artifact_for(path, &content);
        let mut si = HashMap::new();
        si.insert(path.to_string(), nl);
        let si = Rc::new(si);
        let parsed = crate::v1_compiler_parse::parse_with_table(
            crate::v1_compiler_tokenize::module_tokens(artifact),
            si.clone(),
            crate::v1_std_core::empty_intern_table(),
        );
        let module = parsed.result.module.clone().expect("04_infer.dag parses");

        fn walk(n: &Rc<Node>, f: &mut dyn FnMut(&Rc<Node>)) {
            f(n);
            for c in n.children.iter() {
                walk(c, f);
            }
            if let Some(b) = &n.body {
                walk(b, f);
            }
        }
        let mut constructions: Vec<String> = Vec::new();
        let mut projections: Vec<String> = Vec::new();
        let mut authority_seen: Vec<String> = Vec::new();
        for item in crate::v1_std_core::module_items(module).iter() {
            let owner = crate::v1_std_core::authored_name_at(si.clone(), item.clone());
            if AUTHORITY.contains(&owner.as_str()) {
                authority_seen.push(owner.clone());
            }
            walk(item, &mut |n| match n.expr_data.as_ref() {
                ExprData::ExprRecordLit { .. } => {
                    if crate::v1_std_core::record_lit_type_name_at(n.clone(), si.clone()).as_deref()
                        == Some("InferEmissions")
                        && !AUTHORITY.contains(&owner.as_str())
                    {
                        constructions.push(owner.clone());
                    }
                }
                ExprData::ExprFieldAccess { .. } => {
                    let field = crate::v1_std_core::authored_name_at(si.clone(), n.clone());
                    if field != "diagnostics" && field != "provider_demands" {
                        return;
                    }
                    let Some(base) = n.children.get(0) else {
                        return;
                    };
                    let base_name = crate::v1_std_core::authored_name_at(si.clone(), base.clone());
                    let on_emissions = match base.expr_data.as_ref() {
                        ExprData::ExprFieldAccess { .. } => base_name == "emissions",
                        ExprData::ExprVar { .. } => base_name.ends_with("emissions"),
                        _ => false,
                    };
                    if on_emissions && !AUTHORITY.contains(&owner.as_str()) && owner != FINALIZATION
                    {
                        projections.push(format!("{owner}: {base_name}.{field}"));
                    }
                }
                _ => {}
            });
        }
        // The census reads what it claims to read: every authority function was found.
        authority_seen.sort();
        let mut expected: Vec<String> = AUTHORITY.iter().map(|s| s.to_string()).collect();
        expected.sort();
        assert_eq!(
            authority_seen, expected,
            "the census did not find every authority function"
        );
        assert!(
            constructions.is_empty(),
            "InferEmissions built outside its authority: {constructions:?}"
        );
        assert!(
            projections.is_empty(),
            "emissions projected outside a named site: {projections:?}"
        );
    }

    /// A provider whose ACTUAL read fails during acquisition, after its pool answered Holds, refuses
    /// as the model's ModuleUnreadable at its own demanding site -- through the real emit-check pool
    /// answer and the real emit-check read, not an injected error -- and a readable provider demanded
    /// beside it is not reported absent. The provider file is a regular file throughout; its bytes
    /// become invalid UTF-8 between the observation and the acquisition read.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn a_read_failure_during_acquisition_refuses_as_module_unreadable() {
        use crate::std_types::SourceSpan;
        let rel_dir = format!(
            "target/generated_provider_read_probe_{}",
            std::process::id()
        );
        let rel_file = format!("{rel_dir}/read_probe_provider.dag");
        let ws = super::super::process_workspace_root();
        std::fs::create_dir_all(ws.join(&rel_dir)).expect("probe dir");
        std::fs::write(
            ws.join(&rel_file),
            "module test.fixture.read_probe_provider\n\nfn probe_route(s: String) -> Int { 0 }\n",
        )
        .expect("probe provider");
        let mut pool = super::super::build_module_path_index_from_witness_roots();
        pool.insert(
            "test.fixture.read_probe_provider".to_string(),
            rel_file.clone(),
        );
        let answer = |m: &str| super::super::emit_host::fixture_pool_answer(m, &pool);
        assert!(matches!(
            answer("test.fixture.read_probe_provider"),
            PoolAnswer::Holds
        ));
        let site = |start: i64| {
            Rc::new(GeneratedProviderSite {
                cause: GeneratedProviderCause::GeneratedConversionRoute,
                at: Rc::new(SourceSpan {
                    file: "test.dag".to_string(),
                    start,
                    end: start + 5,
                }),
                occurrence: None,
            })
        };
        let demand = |module: &str, decl: &str, start: i64| {
            crate::std_generated_provider::generated_provider_demand(
                Rc::new(DeclarationRef {
                    module_path: module.to_string(),
                    decl_name: decl.to_string(),
                    field: Rc::new(DeclField::WholeDeclaration),
                }),
                site(start),
            )
        };
        let demands: ProviderDemands = Rc::new(im::vector![
            demand("test.fixture.read_probe_provider", "probe_route", 10),
            demand("std.graph", "CallGraph", 30)
        ]);
        let sources = emit_check_sources(
            "module test.fixture.read_probe_consumer\n\nfn one() -> Int { 1 }\n",
            &pool,
        );
        let resolved = compile(&sources);
        let graph = resolved.graph.clone().expect("the consumer compiles");
        let modules = match judge(&demands, &resolved, &answer) {
            ClosureProviderStep::Acquire(m) => m,
            other => panic!(
                "expected Acquire, got refused={:?}",
                refused_classes(&other)
            ),
        };
        assert_eq!(
            modules,
            vec![
                "test.fixture.read_probe_provider".to_string(),
                "std.graph".to_string()
            ]
        );
        // The model judged the pool's Holds; the acquisition read that follows will not succeed.
        std::fs::write(ws.join(&rel_file), [0xffu8, 0xfe, 0xfd]).expect("corrupt the provider");
        let failed = match extend_with_acquired(sources, &modules, &|m: &str| {
            super::super::emit_host::fixture_pool_closure_of(m, &pool)
        })
        .expect("a read failure is not a closure error")
        {
            Extension::Unreadable(failed) => failed,
            Extension::Extended(_) => panic!("the corrupted provider joined the closure"),
            Extension::Stalled => panic!("expected Unreadable, got Stalled"),
            Extension::OutsideIndex(m) => panic!("expected Unreadable, got OutsideIndex({m:?})"),
        };
        assert_eq!(failed, "test.fixture.read_probe_provider");
        let step = unreadable(
            &demands,
            graph.modules.clone(),
            resolved.diagnostics.clone(),
            resolved.source_indices.clone(),
            &failed,
            &answer,
        );
        let refused: Vec<String> = match &step {
            ClosureProviderStep::Refused(diagnostics) => diagnostics
                .iter()
                .map(|d| match d.diagnostic.as_ref() {
                    CompilerDiagnostic::GeneratedProviderUnavailable {
                        declaration,
                        cause,
                        span,
                    } => format!(
                        "{}.{} {cause:?} {}:{}..{}",
                        declaration.module_path,
                        declaration.decl_name,
                        span.file,
                        span.start,
                        span.end
                    ),
                    other => format!("{other:?}"),
                })
                .collect(),
            _ => Vec::new(),
        };
        let _ = std::fs::remove_dir_all(ws.join(&rel_dir));
        assert_eq!(
            refused,
            vec!["test.fixture.read_probe_provider.probe_route UnavailableModuleUnreadable test.dag:10..15".to_string()]
        );
    }

    /// COST RECEIPT, EXACT DEMAND VERSUS CARRIER PRESENCE (option 1b ruling; deferred to PR 2, where a
    /// producer exists). Over the entries listed in GUNBC_COST_ENTRIES (one workspace-relative .dag
    /// path per line), each entry's import closure is compiled through the pipeline and classified:
    /// whether its pass DEMANDS std.coercion.unicode_scalar_unfold (the exact rule) and whether its
    /// closure merely CONTAINS std.algebra, the FreeMonoid carrier's declaring module (the rejected
    /// carrier rule). Printed, never asserted: the numbers are the receipt; the ruling, not the count,
    /// rejected the carrier rule. Also printed: how many modules std.coercion's own closure adds to a
    /// closure that lacks it, the per-closure cost the carrier rule would have paid.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn cost_receipt_exact_demand_versus_carrier_presence() {
        // No population is no observation: it fails rather than passing with nothing measured.
        let list = std::env::var("GUNBC_COST_ENTRIES")
            .expect("cost receipt: GUNBC_COST_ENTRIES unset; no population, no observation");
        let pool = super::super::build_module_path_index_from_witness_roots();
        let route_closure = super::super::emit_host::fixture_pool_closure_of("std.coercion", &pool)
            .expect("std.coercion's closure loads");
        let mut entries = 0usize;
        let mut demanding = 0usize;
        let mut carrier_present = 0usize;
        let mut carrier_without_demand = 0usize;
        let mut added_by_carrier_rule = 0usize;
        let mut skipped = 0usize;
        for path in std::fs::read_to_string(&list)
            .expect("entry list")
            .lines()
            .filter(|l| !l.trim().is_empty())
        {
            let on_disk = super::super::process_workspace_root().join(path.trim());
            let content = match std::fs::read_to_string(&on_disk) {
                Ok(content) => content,
                Err(e) => {
                    skipped += 1;
                    eprintln!("cost receipt skipped: {} unreadable: {e}", path.trim());
                    continue;
                }
            };
            let sources = match super::super::resolve_virtual_source_with_imports(
                path.trim(),
                &content,
                &pool,
            ) {
                Ok(sources) => sources,
                Err(e) => {
                    skipped += 1;
                    eprintln!(
                        "cost receipt skipped: {} closure unresolved: {e}",
                        path.trim()
                    );
                    continue;
                }
            };
            let resolved = compile(&sources);
            entries += 1;
            let demands = resolved.provider_demands.iter().any(|d| {
                d.declaration.module_path == "std.coercion"
                    && d.declaration.decl_name == "unicode_scalar_unfold"
            });
            let has_carrier = sources
                .iter()
                .any(|s| s.path.ends_with("dag/std/algebra.dag"));
            let has_route = sources
                .iter()
                .any(|s| s.path.ends_with("dag/std/coercion.dag"));
            demanding += demands as usize;
            carrier_present += has_carrier as usize;
            if has_carrier && !demands {
                carrier_without_demand += 1;
            }
            let added = if has_carrier && !has_route {
                route_closure
                    .iter()
                    .filter(|r| !sources.iter().any(|s| s.path == r.path))
                    .count()
            } else {
                0
            };
            added_by_carrier_rule += added;
            eprintln!(
                "cost receipt entry: {} closure={} demands_route={demands} carrier_present={has_carrier} carrier_rule_would_add={added}",
                path.trim(),
                sources.len()
            );
        }
        eprintln!(
            "cost receipt: entries={entries} skipped={skipped} demanding_route={demanding} carrier_present={carrier_present} carrier_present_without_demand={carrier_without_demand} modules_the_carrier_rule_would_add={added_by_carrier_rule}"
        );
    }

    /// THE REAL CROSSING THROUGH TWO REAL ADAPTERS (PR 2). The probe is the emit-check u_ row's shape:
    /// a host-text value at a v2.std.text.String formal, importing only v2.std.text, so its authored
    /// closure lacks std.coercion. Through the hermetic adapter (pool empty) the crossing's demand
    /// cannot be met and the compile refuses GeneratedProviderUnavailable -- a class only a generated
    /// demand produces, so the red proves the crossing was entered. Through the emit-check adapter
    /// (the witness-root pool) the same closure acquires std.coercion and compiles with no blocking
    /// diagnostic. Removing either the producer's demand or the adapter's acquisition reds one arm.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn the_real_crossing_refuses_hermetically_and_acquires_through_the_pool() {
        let pool = super::super::build_module_path_index_from_witness_roots();
        let probe = "module test.claim.text_unfold_qualified_probe\nimport v2.std.text { string_is_empty }\nfn take(t: v2.std.text.String) -> Int { 0 }\nfn host_into(s: String) -> Int { take(t: s) }\n";
        let sources = emit_check_sources(probe, &pool);
        // The crossed value is the `s` argument of `take(t: s)`: the refusal is owed at its span.
        let crossed = probe.find("take(t: s)").expect("probe call") + "take(t: ".len();
        assert!(
            !sources
                .iter()
                .any(|s| s.path.ends_with("dag/std/coercion.dag")),
            "the probe's authored closure already holds the route"
        );
        let classes = |r: &ResolvedPipelineResult| -> Vec<String> {
            r.diagnostics
                .iter()
                .filter(|d| {
                    crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone())
                })
                .map(|d| match d.diagnostic.as_ref() {
                    CompilerDiagnostic::GeneratedProviderUnavailable {
                        cause,
                        declaration,
                        span,
                    } => {
                        format!(
                            "GeneratedProviderUnavailable/{cause:?}/{}.{}/{}:{}..{}",
                            declaration.module_path,
                            declaration.decl_name,
                            span.file,
                            span.start,
                            span.end
                        )
                    }
                    other => format!("{other:?}"),
                })
                .collect()
        };
        let hermetic = compile_to_provider_fixed_point(
            sources.clone(),
            &|_: &str| PoolAnswer::Lacks,
            &|m: &str| {
                Err(ClosureOfError::Closure(format!(
                    "hermetic: no pool holds '{m}'"
                )))
            },
        )
        .expect("hermetic compile runs");
        // The typed refusal names the route and is located at the crossed value's authored span.
        // The uncrossed value also trips the text wall and the inhabitance check at the same
        // argument; by ruling (a) those consequences stay (no span-based suppression), and the
        // acquiring arm below shows acquisition eliminates them.
        let refusal = format!(
            "GeneratedProviderUnavailable/UnavailableModuleAbsent/std.coercion.unicode_scalar_unfold/{}:{}..{}",
            super::super::emit_host::FIXTURE_SOURCE_PATH,
            crossed,
            crossed + 1
        );
        assert_eq!(
            classes(&hermetic)
                .iter()
                .filter(|c| c.starts_with("GeneratedProviderUnavailable"))
                .cloned()
                .collect::<Vec<_>>(),
            vec![refusal]
        );
        let acquired = compile_to_provider_fixed_point(
            sources,
            &|m: &str| super::super::emit_host::fixture_pool_answer(m, &pool),
            &|m: &str| super::super::emit_host::fixture_pool_closure_of(m, &pool),
        )
        .expect("acquiring compile runs");
        assert!(
            classes(&acquired).is_empty(),
            "the acquired closure still refuses: {:?}",
            classes(&acquired)
        );
    }
}
