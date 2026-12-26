//! The entry's one path, as one derivation: `--entry` is anchored at the workspace root the
//! same way `--source-root` is, so read, key and reuse answer for the same file whatever the
//! working folder holds. `entry_anchor` folds `.` and `..` before it compares with the root,
//! and it never turns `\` into `/`: two spellings that fold to one path share one key, and a
//! spelling that could name two different files is refused instead of decided quietly.
//!
//! Home: the `cli_run` submodule area; `cli_run` declares the `mod` and re-exports these names,
//! so every consumer reaches them as `crate::cli_run::<name>`.

use std::path::{Path, PathBuf};

/// The entry's one path: the file the read follows, and the workspace-relative spelling every key
/// takes. `--source-root` and `--entry` are anchored at the workspace root the same way.
pub(crate) struct AnchoredEntry {
    /// the path the read follows
    pub read: PathBuf,
    /// the workspace-relative spelling the store scope and the read set key on
    pub identity: String,
}

/// How one spelling lies against the workspace root, before anyone is asked whether a file exists.
pub(crate) enum EntryAnchor {
    UnderRoot {
        identity: String,
        read: PathBuf,
    },
    /// a relative spelling that steps above the root
    LeavesRoot,
    /// an absolute spelling that lies outside the root once folded
    Outside,
}

/// Why a spelling names no entry. Each arm says what was asked and what was tried.
pub(crate) enum AnchoredEntryRefusal {
    LeavesRoot {
        typed: String,
        root: PathBuf,
    },
    Outside {
        typed: String,
        root: PathBuf,
    },
    Ambiguous {
        typed: String,
        root: PathBuf,
        under_root: PathBuf,
        under_cwd: PathBuf,
    },
    /// A spelling that carries `\`: source files are recorded with `/`, so a file of that
    /// name cannot be told apart from the `/` spelling.
    Backslash {
        typed: String,
        slash_spelling: String,
        root: PathBuf,
    },
    /// a spelling carrying `..` where the lexical fold and the followed path land on two files
    AmbiguousLink {
        typed: String,
        folded: PathBuf,
        unfolded: PathBuf,
    },
    Missing {
        typed: String,
        under_root: PathBuf,
        under_cwd: PathBuf,
        /// the working folder holds a file of that spelling, which is what makes this a
        /// folder-decides case rather than a plain missing entry
        cwd_holds: bool,
    },
}

impl std::fmt::Display for AnchoredEntryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LeavesRoot { typed, root } => write!(
                f,
                "--entry {typed} leaves the workspace root {}.\n  \
                 cause: every module a run reads is keyed by its path relative to that root, so a \
                 file outside it has no key.\n  \
                 remedy: name a path under {}, or run from the checkout that holds the file.",
                root.display(),
                root.display()
            ),
            Self::Outside { typed, root } => write!(
                f,
                "--entry {typed} is outside the workspace root {}, once the path is folded.\n  \
                 cause: every module the run reads is keyed by its path relative to the workspace \
                 root, and a path outside it has no such key.\n  \
                 remedy: name a path under {}, or run from the checkout that holds the file.",
                root.display(),
                root.display()
            ),
            Self::Ambiguous {
                typed,
                root,
                under_root,
                under_cwd,
            } => write!(
                f,
                "--entry {typed} names two files, and the working folder would decide which one runs.\n  \
                 cause: the workspace root holds {}, the working folder holds {}.\n  \
                 remedy: run from the workspace root {} for its file, or give the absolute path {} \
                 for the other one.",
                under_root.display(),
                under_cwd.display(),
                root.display(),
                under_cwd.display()
            ),
            Self::Backslash {
                typed,
                slash_spelling,
                root,
            } => write!(
                f,
                "--entry {typed} contains `\\`.\n  cause: source files are recorded with `/`, so a file of that name cannot be told apart from {slash_spelling} under {root:?}\n  remedy: rename the file or give the path with `/`"
            ),
            Self::AmbiguousLink {
                typed,
                folded,
                unfolded,
            } => write!(
                f,
                "--entry {typed} names two files, because `..` folds lexically while a link is \
                 followed to its target.\n  \
                 cause: the fold of the spelling reaches {}, the path as typed reaches {}.\n  \
                 remedy: name the file you mean without `..`, or give its absolute path.",
                folded.display(),
                unfolded.display()
            ),
            Self::Missing {
                typed,
                under_root,
                under_cwd,
                cwd_holds,
            } => {
                if under_root == under_cwd {
                    write!(
                        f,
                        "no entry file for --entry {typed}: {} is not a file.",
                        under_root.display()
                    )
                } else if *cwd_holds {
                    write!(
                        f,
                        "--entry {typed} is not a file under the workspace root: {} is not a file. \
                         The working folder holds {}.\n  \
                         cause: a relative --entry is answered under the workspace root, not under \
                         the working folder, so this run refuses rather than reading the folder's file.\n  \
                         remedy: put the entry at {} under the workspace root, or give the absolute \
                         path of the file you mean.",
                        under_root.display(),
                        under_cwd.display(),
                        under_root.display()
                    )
                } else {
                    write!(
                        f,
                        "no entry file for --entry {typed}: neither {} nor {} is a file.",
                        under_root.display(),
                        under_cwd.display()
                    )
                }
            }
        }
    }
}

/// The parts a spelling keeps when folded onto a base: empty parts and `.` drop out, `..` pops the
/// last kept part, and a `..` that would step above the base is reported. Characters are kept as
/// typed -- on a Unix file system a backslash is an ordinary character in a file name.
fn fold_entry_parts(spelling: &str) -> (Vec<&str>, bool) {
    let mut kept: Vec<&str> = Vec::new();
    let mut stepped_out = false;
    for part in spelling.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                if kept.is_empty() {
                    stepped_out = true;
                } else {
                    kept.pop();
                }
            }
            other => kept.push(other),
        }
    }
    (kept, stepped_out)
}

/// `spelling` joined to `base` the one way: folded, every character as typed.
fn folded_under(spelling: &str, base: &Path) -> PathBuf {
    let (kept, _) = fold_entry_parts(spelling);
    let mut path = if Path::new(spelling).is_absolute() {
        PathBuf::from("/")
    } else {
        base.to_path_buf()
    };
    for part in kept {
        path = path.join(part);
    }
    path
}

/// One spelling, one place against the root: the identity is the folded path relative to it and the
/// path to read is that same fold joined to it, both keeping every character as typed.
pub(crate) fn entry_anchor(spelling: &str, root: &Path) -> EntryAnchor {
    if Path::new(spelling).is_absolute() {
        let folded = folded_under(spelling, root);
        return match folded.strip_prefix(root) {
            Ok(rel) if !rel.as_os_str().is_empty() => EntryAnchor::UnderRoot {
                identity: rel.to_string_lossy().into_owned(),
                read: folded,
            },
            _ => EntryAnchor::Outside,
        };
    }
    let (kept, stepped_out) = fold_entry_parts(spelling);
    if stepped_out {
        return EntryAnchor::LeavesRoot;
    }
    EntryAnchor::UnderRoot {
        identity: kept.join("/"),
        read: folded_under(spelling, root),
    }
}

/// The anchored entry: the read's path and the key's spelling, or why the words name no entry. A
/// relative spelling answers under the root, never under the working folder, and the working folder
/// may hold no other file of that spelling.
pub(crate) fn anchored_entry_path(
    spelling: &str,
    root: &Path,
) -> Result<AnchoredEntry, AnchoredEntryRefusal> {
    let typed = spelling.to_string();
    if typed.contains('\\') {
        let slash_spelling = typed.replace('\\', "/");
        return Err(AnchoredEntryRefusal::Backslash {
            typed,
            slash_spelling,
            root: root.to_path_buf(),
        });
    }
    let (identity, read) = match entry_anchor(spelling, root) {
        EntryAnchor::UnderRoot { identity, read } => (identity, read),
        EntryAnchor::LeavesRoot => {
            return Err(AnchoredEntryRefusal::LeavesRoot {
                typed,
                root: root.to_path_buf(),
            })
        }
        EntryAnchor::Outside => {
            return Err(AnchoredEntryRefusal::Outside {
                typed,
                root: root.to_path_buf(),
            })
        }
    };
    // `..` folds lexically while the operating system follows a link to its target, so a spelling
    // that carries `..` can name two files: the fold's and the one the path reaches. They are
    // compared; a disagreement refuses, naming each.
    if spelling.split('/').any(|part| part == "..") {
        let unfolded = root.join(spelling);
        if unfolded.is_file() && read.is_file() && !same_file(&unfolded, &read) {
            return Err(AnchoredEntryRefusal::AmbiguousLink {
                typed,
                folded: read,
                unfolded,
            });
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| root.to_path_buf());
    let under_cwd = folded_under(spelling, &cwd);
    let cwd_holds_it = under_cwd.is_file();
    if read.is_file() {
        if cwd_holds_it && !same_file(&read, &under_cwd) {
            return Err(AnchoredEntryRefusal::Ambiguous {
                typed,
                root: root.to_path_buf(),
                under_root: read,
                under_cwd,
            });
        }
        return Ok(AnchoredEntry { read, identity });
    }
    // Nothing lies at the spelling under the root. Whether or not the working folder holds a file
    // there, the entry is missing: the folder's file is not read, and both paths are named.
    Err(AnchoredEntryRefusal::Missing {
        typed,
        under_root: read,
        under_cwd,
        cwd_holds: cwd_holds_it,
    })
}

/// The key half of the same fold, for a route whose entry is not a working-tree file.
pub(crate) fn entry_identity(spelling: &str, root: &Path) -> String {
    match entry_anchor(spelling, root) {
        EntryAnchor::UnderRoot { identity, .. } => identity,
        EntryAnchor::LeavesRoot | EntryAnchor::Outside => spelling.to_string(),
    }
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(one), Ok(other)) => one == other,
        _ => a == b,
    }
}
