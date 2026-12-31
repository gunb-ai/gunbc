use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::path::Path;
use std::process::Command;

const MATERIALIZED_TREE_IDENTITY_ENV: &str = "GUNBC_MATERIALIZED_TREE_IDENTITY";

fn validate_materialized_tree_identity(identity: &str) -> bool {
    let hex = identity
        .strip_prefix("tree:sha1:")
        .filter(|hex| hex.len() == 40)
        .or_else(|| {
            identity
                .strip_prefix("tree:sha256:")
                .filter(|hex| hex.len() == 64)
        });
    hex.is_some_and(|hex| {
        hex.bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn git_output(args: &[&str]) -> Option<String> {
    // NO OPTIONAL LOCKS: `git status` refreshes `.git/index` as a side effect, and this script
    // watches that path (`rerun-if-changed` below). Refreshing it DURING the script's own run
    // made the NEXT build see a changed input, rerun the script and recompile the whole crate
    // with nothing changed -- measured 2026-08-30 on srv1 (tree fce29f50, quiescent worktree):
    // cold 444 s, then a no-change build 382 s, then 0 s only once the index had settled; and
    // inside every `--regen-round-cost` round, seed_build and rebuild-from-installed each
    // recompiled the crate at changed_paths=0. `--no-optional-locks` makes the read a read.
    let out = Command::new("git")
        .arg("--no-optional-locks")
        .args(args)
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
    } else {
        None
    }
}

fn watch_git_path(path: &str) {
    if Path::new(path).exists() {
        println!("cargo:rerun-if-changed={path}");
    }
}

// THE BUILD SLICE, ONE SPELLING SHARED WITH THE CRATE. The member set, its watch list and its
// identity come from `src/cli_run/build_slice_identity.rs`, included here and into the crate, so
// the build script and `gunbc test` cannot disagree about what the executable was built from.
#[allow(dead_code)]
#[path = "src/cli_run/build_slice_identity.rs"]
mod build_slice_identity;

/// Watch every build-slice member and stamp the slice identity. Cargo reruns a build script only
/// for the paths it names. The executable's identity must go stale when ANY source it links
/// changes, not only this package's `src`. Measured 2026-09-19 (BuildBuddy, gunbc#11693): with
/// only this package's inputs watched, an unstaged edit to `../stage0_v1_infer/src/lib.rs` was
/// relinked into `gunbc` while `--version` kept reporting the clean commit. The watched roots ARE
/// the hashed roots (`build_slice_roots`), so cargo cannot recompile a member without rerunning
/// this script and restamping. Each linked partition crate is enrolled as its whole directory, so
/// a file added beside its manifest, such as a `build.rs` Cargo discovers, reruns the script too.
///
/// EVERY DISCOVERY FAILURE REFUSES THE BUILD. An unreadable projection, a line naming a directory
/// with no manifest, or an absent member is not "no dependencies". It is a population nobody could
/// complete. The panic is the refusal: Cargo reports a failed build script and nothing links.
fn watch_and_stamp_build_slice(manifest_dir: &Path) {
    let workspace = manifest_dir
        .join("../../..")
        .canonicalize()
        .expect("gunbc build cannot resolve the repository root above src/v1/stage0");
    let roots = build_slice_identity::build_slice_roots(&workspace)
        .unwrap_or_else(|cause| panic!("gunbc build: the build slice is refused: {cause}"));
    for root in &roots {
        println!(
            "cargo:rerun-if-changed={}",
            workspace.join(root.relative()).display()
        );
    }
    let identity = build_slice_identity::build_slice_identity(&workspace).unwrap_or_else(|cause| {
        panic!("gunbc build: the build slice identity is refused: {cause}")
    });
    println!(
        "cargo:rustc-env={}={identity}",
        build_slice_identity::BUILD_SLICE_IDENTITY_ENV
    );
    // THE OTHER CAUSAL INPUT OF THE NATIVE COMPILER'S IDENTITY. `cargo` sets `RUSTC` to the compiler
    // it is driving, so this observes the toolchain that is producing this image — the one fact the
    // slice cannot carry, because the slice is a CHECKOUT's declaration and its toolchain member is
    // the pin. A rustc change is a different compiler, so the identity must move with it; cargo
    // fingerprints the build script on the rustc version, which restamps here. Stamped apart from
    // the slice: `closure_identity::transform_content_digest` folds the two under its own tag, so
    // the compiler identity stays its own quantity and neither is read as the other.
    println!("cargo:rerun-if-env-changed=RUSTC");
    let toolchain =
        build_slice_identity::observed_build_toolchain_identity().unwrap_or_else(|cause| {
            panic!("gunbc build: the build toolchain identity is refused: {cause}")
        });
    println!(
        "cargo:rustc-env={}={toolchain}",
        build_slice_identity::BUILD_TOOLCHAIN_IDENTITY_ENV
    );
}

// THE CENSUS OF RECURSIVE VALUE WALKERS, KEYED ON A PARSE. `main` REFUSES THE BUILD when it finds one,
// so every lane that compiles v1-compiler -- the required lint step among them -- enforces it on every
// merge. It lives here rather than in src/ because every file under src/ is a rostered stage0 surface
// (v2.compiler.self_host.stage0_crate_layout), and a census needs no new seed module.
//
// A function that takes the interpreter's `Value` and calls itself recurses once per level of a
// value, and a value's depth is bounded by the heap, not by any call limit
// (gunbc.recurring_failure_mode recursion_over_value_depth_uncounted_by_the_call_limit). Every such
// self-call must sit INSIDE a closure handed to `value_depth_guarded`, so each level re-checks the
// host stack. The sources are parsed with syn, so comments and string literals cannot satisfy the
// check, and the guard must lexically wrap the recursive call rather than merely appear in the body.
// A file that does not parse refuses rather than being skipped. REACH, stated rather than implied:
// DIRECT self-recursion of free functions and methods (`name(..)`, `Self::name(..)`,
// `self.name(..)`) over a parameter whose type names `Value` outside serde_json. A mutually recursive
// pair, recursion through an operator (`==` reaching PartialEq), or a `Value` reached through a type
// alias is not seen; the Value trait impls (PartialEq, Display, Debug) are guarded by hand and Drop
// is iterative.

// The census judges one file at a time, independently of its path and other files.
// Reuse only successful judgments, scoped to the exact executable (including syn).
// This is disposable Cargo output. Missing or damaged state costs a full census.
// Always discover and read every source again, and always stamp the build slice.
fn census_cache_path() -> Option<std::path::PathBuf> {
    let checker = std::fs::read(std::env::current_exe().ok()?).ok()?;
    Some(
        std::path::PathBuf::from(std::env::var_os("OUT_DIR")?)
            .join(format!("walker-census-{:x}", Sha256::digest(checker))),
    )
}

fn read_census(path: &Path) -> Option<HashSet<[u8; 32]>> {
    let bytes = std::fs::read(path).ok()?;
    let (checksum, body) = bytes.split_at_checked(32)?;
    if body.len() % 32 != 0 || Sha256::digest(body)[..] != *checksum {
        return None;
    }
    Some(
        body.chunks_exact(32)
            .map(|chunk| chunk.try_into().unwrap())
            .collect(),
    )
}

fn save_census(path: &Path, mut passed: Vec<[u8; 32]>) {
    passed.sort_unstable();
    let body = passed.as_flattened();
    let mut bytes = Sha256::digest(body).to_vec();
    bytes.extend_from_slice(body);
    let _ = std::fs::write(path, bytes);
}

/// `path::fn` for every recursive Value walker under `root` whose self-call is not wrapped by the
/// guard, plus every source file that does not parse.
fn unguarded_recursive_value_walkers(root: &Path) -> Vec<String> {
    let cache = census_cache_path();
    let previous = cache.as_deref().and_then(read_census).unwrap_or_default();
    let mut passed = Vec::new();
    let mut findings = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            findings.push(format!("{}: unreadable source directory", dir.display()));
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                pending.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = match std::fs::read_to_string(&path) {
                    Ok(text) => text,
                    Err(e) => {
                        findings.push(format!("{}: unreadable source file: {e}", path.display()));
                        continue;
                    }
                };
                let key: [u8; 32] = Sha256::digest(text.as_bytes()).into();
                if previous.contains(&key) {
                    passed.push(key);
                    continue;
                }
                match judge_source(text) {
                    Ok(unguarded) if unguarded.is_empty() => passed.push(key),
                    Ok(unguarded) => findings.extend(
                        unguarded
                            .into_iter()
                            .map(|name| format!("{}::{name}", path.display())),
                    ),
                    Err(e) => findings.push(format!("{}: does not parse: {e}", path.display())),
                }
            }
        }
    }
    if let Some(path) = cache {
        save_census(&path, passed);
    }
    findings.sort();
    findings
}

/// Host stack syn is granted per level of bracket nesting. syn's parser and visitor recurse once per
/// nested expression, and the generated emitter mirror nests ~2,000 deep: on the build script's
/// default 8 MiB main stack that overflowed, which puts the cost above 4 KiB per level in a debug
/// build script. 64 KiB is sixteen times that bound; the reservation is virtual, so pages a parse does
/// not touch are never committed.
const SYN_STACK_BYTES_PER_NESTING_LEVEL: usize = 64 * 1024;

/// Parses and judges one source file on a thread whose stack is sized from THAT file's measured
/// bracket nesting, rather than on a stack picked once for every input: the recursion's depth is a
/// property of the source, so its stack is derived from the source.
fn judge_source(text: String) -> Result<Vec<String>, String> {
    let stack = (bracket_nesting_depth(&text) + 64) * SYN_STACK_BYTES_PER_NESTING_LEVEL;
    std::thread::Builder::new()
        .stack_size(stack)
        .spawn(move || {
            let file = syn::parse_file(&text).map_err(|e| e.to_string())?;
            let mut census = WalkerCensus::default();
            syn::visit::Visit::visit_file(&mut census, &file);
            Ok(census.unguarded)
        })
        .map_err(|e| format!("could not start the census thread: {e}"))?
        .join()
        .map_err(|_| "the census thread panicked".to_string())?
}

/// Deepest `(`/`[`/`{` nesting, counted iteratively. Brackets inside literals are counted too, which
/// only over-estimates the depth and so only enlarges the stack.
fn bracket_nesting_depth(text: &str) -> usize {
    let (mut depth, mut deepest) = (0usize, 0usize);
    for c in text.chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                deepest = deepest.max(depth);
            }
            ')' | ']' | '}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    deepest
}

#[derive(Default)]
struct WalkerCensus {
    unguarded: Vec<String>,
}

impl<'ast> syn::visit::Visit<'ast> for WalkerCensus {
    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.judge(&item.sig, &item.block);
        syn::visit::visit_item_fn(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.judge(&item.sig, &item.block);
        syn::visit::visit_impl_item_fn(self, item);
    }
}

impl WalkerCensus {
    fn judge(&mut self, sig: &syn::Signature, body: &syn::Block) {
        let takes_value = sig.inputs.iter().any(|input| match input {
            syn::FnArg::Typed(pat) => type_names_interpreter_value(&pat.ty),
            syn::FnArg::Receiver(_) => false,
        });
        if !takes_value {
            return;
        }
        let mut calls = SelfCalls {
            name: sig.ident.to_string(),
            guard_depth: 0,
            unguarded: 0,
        };
        syn::visit::Visit::visit_block(&mut calls, body);
        if calls.unguarded > 0 {
            self.unguarded.push(sig.ident.to_string());
        }
    }
}

/// Whether a parameter type mentions a path ending in `Value` that is not serde_json's.
fn type_names_interpreter_value(ty: &syn::Type) -> bool {
    struct Finder(bool);
    impl<'ast> syn::visit::Visit<'ast> for Finder {
        fn visit_path(&mut self, path: &'ast syn::Path) {
            let is_value = path.segments.last().is_some_and(|s| s.ident == "Value");
            let is_serde_json = path.segments.iter().any(|s| s.ident == "serde_json");
            if is_value && !is_serde_json {
                self.0 = true;
            }
            syn::visit::visit_path(self, path);
        }
    }
    let mut finder = Finder(false);
    syn::visit::Visit::visit_type(&mut finder, ty);
    finder.0
}

/// Counts how many of a function's calls to itself are outside every closure handed to
/// `value_depth_guarded`.
struct SelfCalls {
    name: String,
    guard_depth: usize,
    unguarded: usize,
}

impl SelfCalls {
    fn record(&mut self) {
        if self.guard_depth == 0 {
            self.unguarded += 1;
        }
    }
}

impl<'ast> syn::visit::Visit<'ast> for SelfCalls {
    fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
        let callee = match &*call.func {
            syn::Expr::Path(p) => p.path.segments.last().map(|s| s.ident.to_string()),
            _ => None,
        };
        if callee.as_deref() == Some(self.name.as_str()) {
            self.record();
        }
        if callee.as_deref() == Some("value_depth_guarded") {
            self.visit_expr(&call.func);
            self.guard_depth += 1;
            for arg in &call.args {
                self.visit_expr(arg);
            }
            self.guard_depth -= 1;
        } else {
            syn::visit::visit_expr_call(self, call);
        }
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        if call.method == self.name.as_str()
            && matches!(&*call.receiver, syn::Expr::Path(p) if p.path.is_ident("self"))
        {
            self.record();
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    // A nested fn item is judged on its own by WalkerCensus; its calls are not this body's.
    fn visit_item_fn(&mut self, _item: &'ast syn::ItemFn) {}
}

fn main() {
    // Re-run when the binary's Rust inputs change so a clean build cannot keep its
    // identity after those inputs become dirty. Watching the repository root would
    // include `target/` and make build output invalidate its own build script. This
    // package's build.rs, Cargo.toml and src are build-slice members, watched below.
    println!("cargo:rerun-if-env-changed={MATERIALIZED_TREE_IDENTITY_ENV}");
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR")
        .expect("gunbc build: Cargo did not supply CARGO_MANIFEST_DIR to the build script");
    watch_and_stamp_build_slice(Path::new(&manifest_dir));
    let unguarded = unguarded_recursive_value_walkers(&Path::new(&manifest_dir).join("src"));
    assert!(
        unguarded.is_empty(),
        "gunbc build: recursive Value walkers that do not run under value_depth_guarded would abort \
         the process on a deep value (gunbc.recurring_failure_mode \
         recursion_over_value_depth_uncounted_by_the_call_limit): {unguarded:?}"
    );

    // Ask Git for its real paths: a linked worktree's `.git` is a pointer file, and a branch's
    // HEAD file contains only a stable symbolic-ref name. Watch both the worktree HEAD and its
    // resolved loose ref so every commit invalidates the identity. When the ref is packed, watch
    // its parent directory as well: the next commit creates the loose ref there. `packed-refs`
    // covers repacks, and the index covers staged/unstaged transitions whose source bytes do not
    // change. Existing paths only are enrolled because Cargo treats a missing watched path as
    // perpetually stale.
    if let Some(head_path) = git_output(&["rev-parse", "--git-path", "HEAD"]) {
        watch_git_path(&head_path);
    }
    if let Some(head_ref) = git_output(&["symbolic-ref", "-q", "HEAD"]) {
        if let Some(ref_path) = git_output(&["rev-parse", "--git-path", &head_ref]) {
            if Path::new(&ref_path).exists() {
                watch_git_path(&ref_path);
            } else if let Some(parent) = Path::new(&ref_path).parent().and_then(Path::to_str) {
                watch_git_path(parent);
            }
        }
    }
    for git_name in ["packed-refs", "index"] {
        if let Some(path) = git_output(&["rev-parse", "--git-path", git_name]) {
            watch_git_path(&path);
        }
    }

    let identity = match std::env::var(MATERIALIZED_TREE_IDENTITY_ENV) {
        Ok(materialized) => {
            assert!(
                validate_materialized_tree_identity(&materialized),
                "gunbc build received an invalid materialized-tree identity; expected tree:sha1:<40 lowercase hex> or tree:sha256:<64 lowercase hex>"
            );
            materialized
        }
        Err(std::env::VarError::NotUnicode(_)) => {
            panic!("gunbc build received a non-Unicode materialized-tree identity")
        }
        Err(std::env::VarError::NotPresent) => {
            let commit = git_output(&["rev-parse", "HEAD"]).expect(
                "gunbc build cannot observe its source commit: `git rev-parse HEAD` failed or Git is unavailable",
            );
            assert!(
                commit.len() == 40 && commit.bytes().all(|byte| byte.is_ascii_hexdigit()),
                "gunbc build received a non-40-hex source commit from `git rev-parse HEAD`"
            );
            let dirty = git_output(&["status", "--porcelain"])
                .map(|s| !s.is_empty())
                .unwrap_or(true);
            if dirty {
                format!("{commit}-dirty")
            } else {
                commit
            }
        }
    };
    println!("cargo:rustc-env=GUNBC_BUILD_IDENTITY={identity}");
}
