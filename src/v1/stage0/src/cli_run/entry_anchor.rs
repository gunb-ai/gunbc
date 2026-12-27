//! One derivation gives the entry its path and its identity: a plain path from the workspace root
//! (`./` may lead it and carries no meaning) or an absolute path inside that root -- or the refusal
//! that says what the reader looked for. The identity is the path relative to that root, joined from
//! the names the spelling holds, so it does not move when one file is spelled two ways.

use std::fs;
use std::path::{Component, Path};

/// The entry as the reader reached it, and the identity every later lookup uses for it.
#[derive(Debug)]
pub struct AnchoredEntry {
    /// The path the reader followed, as the text every later route names it by: always under `root`,
    /// and nameable exactly -- a root the reader could not name is refused rather than followed.
    pub read: String,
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

/// The two shape refusals every caller of the plain rule answers with, named once so the anchored
/// route can put them ahead of the root strip.
const EMPTY: &str = "no path was given for the entry";
const BACKSLASH: &str = "the spelling holds a `\\`, and source files are recorded with `/`, so a \
                         file of that name can't be told apart from its `/` spelling";
const IMPURE: &str = "a path component steps out of its folder (`..`), or is no name";
// Only the root can be at fault below: the names under it come from the spelling, which the plain
// rule already keeps to text. A root either of these holds makes the file unreachable BY NAME.
const ROOT_NOT_TEXT: &str = "the workspace root is no UTF-8 text, so a route naming it with a \
                            replacement opens another file than the one admitted here";
const ROOT_BACKSLASH: &str =
    "the workspace root holds a `\\`, which the keying rewrites to `/`, so a \
                             route would follow another file than the one admitted here";

fn root_unnameable(typed: &str, root: &Path, read: &Path, reason: &str) -> AnchoredEntryRefusal {
    AnchoredEntryRefusal {
        phase: "root-admission",
        text: format!(
            "the entry `{typed}` cannot be read under the workspace root {root:?}. cause: {reason}: \
             the file admitted stands at {read:?}. remedy: run from a checkout whose path is UTF-8 \
             text with no `\\` in it."
        ),
    }
}

/// The one plain-path rule every entry spelling answers, run route and source slice alike: the
/// names the path holds, joined by `/` -- so `dag/./x.dag`, `dag//x.dag` and `./dag/x.dag` all come
/// back `dag/x.dag`, one file one identity. Anything else refuses.
pub(crate) fn plain_entry(spelling: &str) -> Result<String, &'static str> {
    if spelling.is_empty() {
        return Err(EMPTY);
    }
    if spelling.contains('\\') {
        return Err(BACKSLASH);
    }
    let mut names = Vec::new();
    for part in Path::new(spelling).components() {
        match part {
            Component::Normal(name) => names.push(name.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => return Err(IMPURE),
        }
    }
    if names.is_empty() {
        return Err(EMPTY);
    }
    Ok(names.join("/"))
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
    let phrase = Path::new(spelling).strip_prefix(root).map_or_else(
        |_| spelling.to_string(),
        |rest| rest.to_string_lossy().into_owned(),
    );
    plain_entry(&phrase).unwrap_or(phrase)
}

/// The entry's path and its identity, as one answer. A relative spelling names a file under the
/// workspace root -- the folder the reader runs in decides nothing -- and an absolute one must name
/// a file that root holds.
pub fn anchored_entry_path(
    entry_spelling: &str,
    root: &Path,
) -> Result<AnchoredEntry, AnchoredEntryRefusal> {
    let typed = entry_spelling;
    if typed.is_empty() {
        return Err(not_plain(typed, EMPTY));
    }
    if typed.contains('\\') {
        return Err(not_plain(typed, BACKSLASH));
    }
    let given = Path::new(typed);
    // The reader's own folder is consulted for a relative spelling only: an absolute one already
    // names the file, and its remedy is the absolute path itself.
    let (identity, elsewhere) = if given.is_absolute() {
        let rest = relative_to_root(given, root).ok_or_else(|| outside(typed, root))?;
        (
            plain_entry(&rest).map_err(|reason| not_plain(typed, reason))?,
            None,
        )
    } else {
        let identity = plain_entry(typed).map_err(|reason| not_plain(typed, reason))?;
        let current = std::env::current_dir().unwrap_or_else(|_| root.to_path_buf());
        let other = current.join(&identity);
        (identity, other.is_file().then_some(other))
    };
    let read = root.join(&identity);
    // WHAT ADMISSION CHECKED is what every later route must open, and those routes name the file as
    // text: a root they cannot name exactly is refused here, never followed by its lossy spelling.
    let Some(read_text) = read.to_str() else {
        return Err(root_unnameable(typed, root, &read, ROOT_NOT_TEXT));
    };
    if read_text.contains('\\') {
        return Err(root_unnameable(typed, root, &read, ROOT_BACKSLASH));
    }
    if !read.is_file() {
        return Err(missing(typed, &read, root, elsewhere.as_deref()));
    }
    // A second, different file of the same relative spelling in the reader's folder makes that
    // spelling mean two things at once; it is refused, not left behind.
    let clash = elsewhere.filter(|other| other != &read && !same_file(&read, other));
    if let Some(other) = clash {
        return Err(ambiguous(typed, &read, &other));
    }
    Ok(AnchoredEntry {
        read: read_text.to_string(),
        identity,
    })
}
