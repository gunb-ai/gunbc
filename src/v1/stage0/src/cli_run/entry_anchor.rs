//! One derivation gives the entry its path and its identity: a plain path from the workspace root
//! (`./` may lead it and carries no meaning) or an absolute path inside that root -- or the refusal
//! that says what the reader looked for. The identity is the path relative to that root, so it does
//! not move when one file is spelled two ways, and it never leaves a derivation whose read refused.

use std::fs;
use std::path::{Component, Path, PathBuf};

/// The entry as the reader reached it, and the identity every later lookup uses for it.
pub struct AnchoredEntry {
    /// The path the reader followed: always under `root`.
    pub read: PathBuf,
    /// The path relative to the workspace root, in `/` separators.
    pub identity: String,
}

/// Why an entry spelling yields neither a path nor an identity, carrying the phase a route reports
/// it under: an entry the root does not hold is refused as far out as a CLI argument still is.
#[derive(Debug)]
pub struct AnchoredEntryRefusal {
    pub phase: &'static str,
    pub text: String,
}

impl std::fmt::Display for AnchoredEntryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.text)
    }
}

/// No plain path, for the two readers of an entry and for the slice's own.
pub(crate) fn not_plain(typed: &str, reason: &str) -> AnchoredEntryRefusal {
    AnchoredEntryRefusal {
        phase: "entry-read",
        text: format!(
            "the entry `{typed}` is not a plain path. cause: {reason}. \
             remedy: name the file with a plain path from the workspace root, \
             or give its absolute path inside the root."
        ),
    }
}

fn outside(typed: &str, root: &Path) -> AnchoredEntryRefusal {
    AnchoredEntryRefusal {
        phase: "entry-admission",
        text: format!(
            "the entry `{typed}` is outside the workspace root {root:?}. cause: it is an absolute \
             path and that root holds no such file. remedy: name a file inside the checkout, \
             or run from the checkout that holds the file."
        ),
    }
}

fn missing(
    typed: &str,
    path: &Path,
    root: &Path,
    elsewhere: Option<&Path>,
) -> AnchoredEntryRefusal {
    let seen = match elsewhere {
        Some(other) => format!(", though the folder the reader runs in holds {other:?}"),
        None => String::new(),
    };
    AnchoredEntryRefusal {
        phase: "entry-read",
        text: format!(
            "the entry `{typed}` does not exist: no file at {path:?}. \
             cause: the workspace root is {root:?} and it holds no such file{seen}. \
             remedy: name the entry with a plain path from the workspace root, \
             or give the absolute path of the file you mean."
        ),
    }
}

fn ambiguous(typed: &str, path: &Path, other: &Path) -> AnchoredEntryRefusal {
    AnchoredEntryRefusal {
        phase: "entry-read",
        text: format!(
            "the entry `{typed}` is ambiguous. cause: two different files stand under that one \
             spelling: {path:?} under the workspace root, and {other:?} under the folder the reader \
             runs in. remedy: give the absolute path of the file you mean."
        ),
    }
}

/// The one plain-path rule every entry spelling answers, run route and source slice alike.
pub(crate) fn plain_entry(spelling: &str) -> Result<String, &'static str> {
    if spelling.is_empty() {
        return Err("no path was given for the entry");
    }
    if spelling.contains('\\') {
        return Err(
            "the spelling holds a `\\`, and source files are recorded with `/`, so a file of \
             that name can't be told apart from its `/` spelling",
        );
    }
    let spelled = spelling.strip_prefix("./").unwrap_or(spelling);
    if spelled.is_empty()
        || !Path::new(spelled)
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
    {
        return Err("a path component steps out of its folder (`..`), or is no name");
    }
    Ok(spelled.to_string())
}

/// The path `given` names relative to `root`, when it lies under it.
fn relative_to_root(given: &Path, root: &Path) -> Option<String> {
    given
        .strip_prefix(root)
        .ok()
        .map(|rest| rest.to_string_lossy().into_owned())
}

/// Whether two paths reach one file: the folder the reader runs in may BE the root, or a link into
/// it, and then one spelling names one entry.
fn same_file(one: &Path, other: &Path) -> bool {
    fs::canonicalize(one).ok() == fs::canonicalize(other).ok()
}

/// The identity of `spelling` under `root`, for a caller that keys after a load already admitted it.
/// A spelling that is no plain path comes back as given: unreachable past the load, and staying
/// total keeps this a key helper rather than a second gate.
pub fn entry_identity(spelling: &str, root: &Path) -> String {
    let plain = plain_entry(spelling.trim()).unwrap_or_else(|_| spelling.trim().to_string());
    let spelled = Path::new(&plain);
    let under = if spelled.is_absolute() {
        spelled.to_path_buf()
    } else {
        root.join(&plain)
    };
    relative_to_root(&under, root).unwrap_or(plain)
}

/// The entry's path and its identity, as one answer. A relative spelling names a file under the
/// workspace root -- the folder the reader runs in decides nothing -- and an absolute one must name
/// a file that root holds.
pub fn anchored_entry_path(
    entry_spelling: &str,
    root: &Path,
) -> Result<AnchoredEntry, AnchoredEntryRefusal> {
    let typed = entry_spelling.trim();
    let given = Path::new(typed);
    let plain = plain_entry(typed).map_err(|reason| not_plain(typed, reason))?;
    let identity = if given.is_absolute() {
        relative_to_root(given, root).ok_or_else(|| outside(typed, root))?
    } else {
        plain
    };
    let read = root.join(&identity);
    let current = std::env::current_dir().unwrap_or_else(|_| root.to_path_buf());
    let from_current = current.join(&identity);
    if !read.is_file() {
        return Err(missing(
            typed,
            &read,
            root,
            from_current.is_file().then_some(from_current.as_path()),
        ));
    }
    // A different file of the same spelling in the reader's own folder is refused, not left behind:
    // which file a spelling means must not depend on a folder the caller never named.
    if from_current != read && from_current.is_file() && !same_file(&read, &from_current) {
        return Err(ambiguous(typed, &read, &from_current));
    }
    Ok(AnchoredEntry { read, identity })
}
