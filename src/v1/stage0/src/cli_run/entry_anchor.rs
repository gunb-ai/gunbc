use std::path::Path;
use std::rc::Rc;

use crate::gunbc_entry_one_path as rule;

#[derive(Debug, Clone)]
pub struct AnchoredEntry {
    pub read: String,
    pub identity: String,
}

#[derive(Debug)]
pub struct AnchoredEntryRefusal {
    pub phase: String,
    pub text: String,
}

impl std::fmt::Display for AnchoredEntryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

fn root_as_text(root: &Path) -> Rc<rule::RootText> {
    Rc::new(match root.to_str() {
        Some(name) => rule::RootText::RootAsText {
            text: name.to_string(),
        },
        None => rule::RootText::RootNoText {
            display: root.to_string_lossy().into_owned(),
        },
    })
}

fn folder_as_text() -> Option<String> {
    std::env::current_dir()
        .ok()
        .and_then(|dir| dir.to_str().map(|name| name.to_string()))
}

pub fn anchored_entry_path(
    entry_spelling: &str,
    root: &Path,
) -> Result<AnchoredEntry, AnchoredEntryRefusal> {
    let shape = rule::entry_shape(entry_spelling.to_string(), root_as_text(root));
    let facts = match &*rule::entry_probes(shape, folder_as_text()) {
        rule::ProbePlan::ProbeNothing { shape } => Rc::new(rule::EntryFacts::FactsRefused {
            shape: shape.clone(),
        }),
        rule::ProbePlan::ProbeRootOnly { shape, read } => {
            rule::facts_root_only(shape.clone(), Path::new(read).is_file())
        }
        rule::ProbePlan::ProbeFolderToo {
            shape,
            read,
            other,
            folder,
        } => {
            let root_holds = Path::new(read).is_file();
            let folder_holds = Path::new(other).is_file();
            rule::facts_after_probes(
                shape.clone(),
                folder.clone(),
                root_holds,
                folder_holds,
                same_file(read, other),
            )
        }
    };
    let verdict = rule::entry_verdict(facts);
    match &*verdict {
        rule::EntryVerdict::Found { read, identity } => Ok(AnchoredEntry {
            read: read.clone(),
            identity: identity.clone(),
        }),
        rule::EntryVerdict::Refused { .. } => Err(AnchoredEntryRefusal {
            phase: rule::entry_verdict_phase(verdict.clone()),
            text: rule::entry_verdict_text(verdict),
        }),
    }
}

fn same_file(one: &str, other: &str) -> Option<bool> {
    match (std::fs::canonicalize(one), std::fs::canonicalize(other)) {
        (Ok(one), Ok(other)) => Some(one == other),
        _ => None,
    }
}

pub fn entry_identity(entry_spelling: &str, root: &Path) -> String {
    rule::entry_identity(entry_spelling.to_string(), root_as_text(root))
}

pub fn plain_entry(spelling: &str) -> Result<String, rule::NotPlainCause> {
    match &*rule::plain_fold(spelling.to_string()) {
        rule::FoldResult::Folded { identity } => Ok(identity.clone()),
        rule::FoldResult::FoldRefused { cause } => Err(*cause),
    }
}

pub fn plain_cause_text(cause: &rule::NotPlainCause) -> String {
    rule::not_plain_cause_text(*cause)
}

pub(crate) fn not_plain(typed: &str, cause: &rule::NotPlainCause) -> AnchoredEntryRefusal {
    let reason = Rc::new(rule::EntryRefusalReason::ReasonNotPlain { cause: *cause });
    AnchoredEntryRefusal {
        phase: rule::entry_refusal_phase(reason.clone()),
        text: rule::entry_refusal_sentence(reason, typed.to_string(), String::new(), String::new()),
    }
}
