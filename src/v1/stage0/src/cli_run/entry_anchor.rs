use std::path::Path;
use std::rc::Rc;

use crate::gunbc_entry_one_path as rule;

pub use rule::{AdmittedEntry, EntryRefusal};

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

fn folder_as_text() -> Rc<rule::FolderText> {
    match std::env::current_dir() {
        Ok(dir) => match dir.to_str() {
            Some(name) => Rc::new(rule::FolderText::FolderAt {
                path: name.to_string(),
            }),
            None => Rc::new(rule::FolderText::FolderNoText {
                display: dir.to_string_lossy().into_owned(),
            }),
        },
        Err(failure) => Rc::new(rule::FolderText::FolderUnobservable {
            display: "<unknown>".to_string(),
            failure: failure.to_string(),
        }),
    }
}

fn probe(path: &str) -> Rc<rule::PathProbe> {
    match std::fs::metadata(path) {
        Ok(meta) if meta.is_file() => Rc::new(rule::PathProbe::There),
        Ok(_) => Rc::new(rule::PathProbe::NotThere),
        Err(failure) if is_absent(failure.kind()) => Rc::new(rule::PathProbe::NotThere),
        Err(failure) => Rc::new(rule::PathProbe::CouldNotRead {
            cause: format!("{path}: {failure}"),
        }),
    }
}

fn is_absent(kind: std::io::ErrorKind) -> bool {
    kind == std::io::ErrorKind::NotFound || kind == std::io::ErrorKind::NotADirectory
}

fn same_file(one: &str, other: &str) -> Option<bool> {
    match (std::fs::canonicalize(one), std::fs::canonicalize(other)) {
        (Ok(one), Ok(other)) => Some(one == other),
        _ => None,
    }
}

pub fn admit_entry(entry_spelling: &str, root: &Path) -> Result<AdmittedEntry, EntryRefusal> {
    let shape = rule::entry_shape(entry_spelling.to_string(), root_as_text(root));
    let plan = rule::entry_probes(shape, folder_as_text());
    let (root_answer, folder_answer, same_answer) = match &*plan {
        rule::ProbePlan::ProbeRootOnly { read, .. } => (Some(probe(read)), None, None),
        rule::ProbePlan::ProbeFolderToo { read, other, .. } => (
            Some(probe(read)),
            Some(probe(other)),
            same_file(read, other),
        ),
        _ => (None, None, None),
    };
    let facts = rule::facts_of_plan(plan, root_answer, folder_answer, same_answer);
    match rule::entry_verdict(facts).as_ref() {
        rule::EntryVerdict::Found { entry } => Ok(entry.as_ref().clone()),
        rule::EntryVerdict::Refused { refusal } => Err(refusal.as_ref().clone()),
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

pub(crate) fn not_plain(typed: &str, cause: &rule::NotPlainCause) -> EntryRefusal {
    rule::not_plain_refusal(*cause, typed.to_string())
        .as_ref()
        .clone()
}
