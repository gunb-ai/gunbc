//! Whole-emitted-closure assembly for curated self-host behavioral receipts.
//! Authority: gunbc.instruments.self_host_curated_seed_linked_harness (5-arm design).
//! dissolve-on: v2 std self-emits + gunbc emits seed-linked extern imports.

use sha2::Digest;
use std::fs;
use std::path::{Path, PathBuf};

use v1_compiler::gunbc_rust_emitted_edge::rust_module_emit_filename;
use v1_compiler::gunbc_stage0_stage0_emitted_population_manifest::{
    emitted_population_manifest_basename, emitted_population_paths_from_manifest,
};

#[derive(Debug)]
pub enum AssemblyError {
    MissingEntryFile {
        path: PathBuf,
    },
    EntryMutated {
        before: String,
        after: String,
    },
    MissingPopulationManifest {
        path: PathBuf,
    },
    EmptyPopulationManifest {
        path: PathBuf,
    },
    RefusedDeclaredMember {
        declared_path: String,
        reason: String,
    },
    Io(std::io::Error),
}

impl std::fmt::Display for AssemblyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::MissingEntryFile { path } => write!(f, "missing entry module file {path:?}"),
            Self::EntryMutated { before, after } => {
                write!(
                    f,
                    "entry module mutated during assembly ({before} != {after})"
                )
            }
            Self::MissingPopulationManifest { path } => {
                write!(f, "missing emitted-population manifest {path:?}")
            }
            Self::EmptyPopulationManifest { path } => write!(
                f,
                "{path:?} carried no declared paths -- it is not the emitted-population manifest"
            ),
            Self::RefusedDeclaredMember {
                declared_path,
                reason,
            } => {
                write!(
                    f,
                    "refused declared emitted member {declared_path}: {reason}"
                )
            }
            Self::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for AssemblyError {}

impl From<std::io::Error> for AssemblyError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

pub fn dag_entry_rust_module(dag_path: &Path) -> Result<String, AssemblyError> {
    let content = fs::read_to_string(dag_path)?;
    let qualified =
        v1_compiler::cli_run::extract_module_path_public(&content).ok_or_else(|| {
            AssemblyError::RefusedDeclaredMember {
                declared_path: dag_path.display().to_string(),
                reason: "no module line".to_string(),
            }
        })?;
    Ok(rust_module_emit_filename(qualified))
}

fn sha256_hex(path: &Path) -> Result<String, AssemblyError> {
    use std::io::Read;
    let mut file = fs::File::open(path)?;
    let mut hasher = sha2::Sha256::new();
    let mut buf = [0u8; 8192];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// Use the same emitted manifest reader as stage0 regeneration.
/// Lines without the declared prefix contribute no path.
fn declared_emitted_paths(manifest: &Path) -> Result<Vec<String>, AssemblyError> {
    let content = fs::read_to_string(manifest)?;
    Ok(emitted_population_paths_from_manifest(content)
        .iter()
        .cloned()
        .collect())
}

/// The emit-artifact sanitize scaffold is DISSOLVED (2026-07-23): its last rule
/// (dedupe symbols across `pub use` lines) moved to the emitter's construction
/// seam (`strip_repeated_use_symbols` in v1.compiler.emit_rust), and the 21-module
/// curated sweep census (a probe TSV deleted 2026-08-16 (operator: delete anything not actively derived),
/// raw_dup_pub_use column, measured on the RAW emit before assembly) shows zero
/// firings. Emit-retained artifacts are now byte-untouched by assembly.
///
/// Assembly arms: entry untouched · whole-closure emit-retain default (typed refusal only
/// when a member the emitter DECLARED it produced is not on disk).
///
/// THE LAST RUST TEXT-PARSE ON THIS PATH IS GONE, AND WITH IT THE SECOND AUTHORITY OVER
/// EMITTED-POPULATION MEMBERSHIP. The prior revision derived the population from `lib.rs`'s
/// `pub mod` lines and asserted a sibling `.rs` for each — one emit artifact against another,
/// since `lib.rs`'s mod list is rendered FROM the module list the writer writes out, so it could
/// only agree with itself; its only reachable red was a hand-authored `lib.rs`. Now the emitter
/// DECLARES the paths it produced and assembly refuses if any is not materialized in `out_dir`:
/// strictly wider coverage (`Cargo.toml`, `lib.rs`, `main.rs`, every module, every test file and
/// the manifest itself) obtained by deleting a parser rather than adding a check.
///
/// `BOOTSTRAP_INLINE_MODS` GOES WITH IT. It named `NonEmptyVec` and `NonEmptyBTreeSet`, which
/// existed only because a hand-authored shim `lib.rs` can carry `pub mod` lines for wrappers the
/// emitter inlines as bare `struct`s. The manifest never declares them — they are not files — so
/// the skip has no subject: the tolerated state is unrepresentable in the population assembly
/// reads, gunbc.design_argument::guarantee_ladder's top rung rather than the one below it.
///
/// THE COMPILER-SEED-RE-EXPORT ARM WAS DELETED EARLIER (gunbc#8690), AND WITH IT THE ONLY READ
/// OF THE COMMITTED SEED `lib.rs`. That arm replaced a member's emitted bytes with
/// `pub use v1_compiler::{mod}::*` when the seed's `lib.rs` text carried a matching `pub mod`
/// line — a second authority over seed mod-tree membership, text-parsed from a file whose modeled
/// authority is `v2.compiler.self_host.stage0_crate_layout`. The `repo_root` PARAMETER went with
/// it, so no assembly input can derive the seed `lib.rs` location.
/// `closure_compiler_mod_stays_emit_retained` stays enrolled as the regression control for that
/// climb (gunbc.design_argument::guarantee_ladder (dissolution on climb)): a compiler-family closure member keeps its emitted bytes and never
/// becomes a `pub use v1_compiler::` re-export.
pub fn assemble_seed_linked_closure(out_dir: &Path, entry_dag: &Path) -> Result<(), AssemblyError> {
    let src_dir = out_dir.join("src");
    let manifest_path = src_dir.join(emitted_population_manifest_basename());
    let entry_mod = dag_entry_rust_module(entry_dag)?;

    if !manifest_path.is_file() {
        return Err(AssemblyError::MissingPopulationManifest {
            path: manifest_path,
        });
    }
    let declared = declared_emitted_paths(&manifest_path)?;
    if declared.is_empty() {
        return Err(AssemblyError::EmptyPopulationManifest {
            path: manifest_path,
        });
    }

    // THE ENTRY IS FOUND WHERE THE POPULATION SAYS IT IS. The workspace realization
    // (`v1.compiler.emitted_workspace`) places module files where the partition crates include
    // them from, and renders this manifest over those realized paths, so the manifest is the one
    // authority for where `<entry>.rs` lives; a fixed `src/<entry>.rs` would be a second one.
    let entry_name = format!("{entry_mod}.rs");
    let entry_file = declared
        .iter()
        .find(|path| {
            Path::new(path)
                .file_name()
                .map(|n| n == entry_name.as_str())
                .unwrap_or(false)
        })
        .map(|path| out_dir.join(path))
        .ok_or_else(|| AssemblyError::MissingEntryFile {
            path: src_dir.join(&entry_name),
        })?;
    if !entry_file.is_file() {
        return Err(AssemblyError::MissingEntryFile { path: entry_file });
    }

    let entry_hash_before = sha256_hex(&entry_file)?;

    for declared_path in declared {
        if !out_dir.join(&declared_path).is_file() {
            return Err(AssemblyError::RefusedDeclaredMember {
                declared_path,
                reason: "declared emitted path missing from out_dir".to_string(),
            });
        }
    }

    let entry_hash_after = sha256_hex(&entry_file)?;
    if entry_hash_before != entry_hash_after {
        return Err(AssemblyError::EntryMutated {
            before: entry_hash_before,
            after: entry_hash_after,
        });
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use v1_compiler::cli_run::{local_emit_compile_probe_root, PrivateProbeRoot};

    /// Write the emitter's own declaration of what it produced, under the shared grammar.
    ///
    /// Built as `emit_emitted_population_manifest` does -- one prefixed line per produced path,
    /// the manifest naming itself, sorted -- not hand-spelled `// ` and `\n`, so a grammar change
    /// moves both ends at once.
    fn write_population_manifest(out: &Path, paths: &[String]) -> Result<(), AssemblyError> {
        let text = v1_compiler::v1_compiler_emit_rust::emit_emitted_population_manifest(
            std::rc::Rc::new(paths.iter().cloned().collect::<im::Vector<String>>()),
        );
        fs::write(
            out.join("src").join(emitted_population_manifest_basename()),
            text.content.as_str(),
        )?;
        Ok(())
    }

    // Name each member once in lib.rs and check the emitted bytes after assembly.
    fn assemble(entry: &str, deps: &[(&str, &str)]) -> PrivateProbeRoot {
        let root = local_emit_compile_probe_root().expect("private assembly fixture");
        let out = root.join("out");
        fs::create_dir_all(out.join("src")).expect("src");
        let module = format!("v2_compiler_{entry}");
        let mut members = vec![(module.as_str(), "// entry\n")];
        members.extend_from_slice(deps);
        let mut lib = String::new();
        let mut paths = vec![String::from("src/lib.rs")];
        for (name, body) in &members {
            lib.push_str(&format!("pub mod {name};\n"));
            let path = format!("src/{name}.rs");
            fs::write(out.join(&path), body).expect("write member");
            paths.push(path);
        }
        fs::write(out.join("src/lib.rs"), &lib).expect("lib");
        write_population_manifest(&out, &paths).expect("manifest");
        let dag = entry_dag(&root, entry, &format!("v2.compiler.{entry}"));
        assemble_seed_linked_closure(&out, &dag).expect("assemble");
        for (name, body) in members {
            let kept = fs::read_to_string(out.join(format!("src/{name}.rs"))).expect("member");
            assert_eq!(kept, body, "assembly changed {name}");
        }
        root
    }

    fn entry_dag(root: &Path, stem: &str, module: &str) -> PathBuf {
        let repo = root.join("repo");
        let dag = repo.join(format!("src/v2/compiler/{stem}.dag"));
        fs::create_dir_all(dag.parent().unwrap()).expect("dag dir");
        fs::write(&dag, format!("module {module}\n")).expect("dag");
        dag
    }

    #[test]
    fn std_prefix_deps_are_emit_retained_not_refused() {
        assemble(
            "tokenize",
            &[
                ("std_error_primitives", "// emitted std_error_primitives\n"),
                ("std_algebra", "// emitted std_algebra\n"),
            ],
        );
    }

    #[test]
    // REGRESSION CONTROL for the deleted compiler-seed-re-export arm. Its former subject -- a
    // seed `lib.rs` with the same `pub mod` line -- is unconstructible: assembly takes no repo
    // root. What remains checkable is that a compiler-family closure member keeps its EMITTED
    // bytes and never becomes a `pub use v1_compiler::` re-export. `ResolvedTree` is the
    // discriminating payload: the type surface a seed stub would have lacked.
    fn closure_compiler_mod_stays_emit_retained() {
        assemble(
            "infer",
            &[("v2_compiler_resolve", "pub struct ResolvedTree;\n")],
        );
    }

    #[test]
    fn deliberate_red_control_broken_closure_dep_surfaces_at_cargo() {
        let root = assemble(
            "tokenize",
            &[("v2_compiler_resolve", "pub fn broken_syntax(] {}\n")],
        );
        let out = root.join("out");
        fs::write(
            out.join("Cargo.toml"),
            "[package]\nname = \"red_control\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"src/lib.rs\"\n\n[workspace]\n",
        )
        .expect("cargo");
        let build = || {
            std::process::Command::new("cargo")
                .args(["build", "--offline", "--lib", "--color", "never"])
                .current_dir(&out)
                .env("CARGO_TARGET_DIR", out.join("target"))
                .env("RUSTC_WRAPPER", "")
                .output()
                .expect("cargo")
        };
        let broken = build();
        let diagnostic = String::from_utf8_lossy(&broken.stderr);
        assert!(
            !broken.status.success()
                && diagnostic.contains("src/v2_compiler_resolve.rs:1:")
                && diagnostic.contains("broken_syntax"),
            "expected the planted syntax error: {diagnostic}"
        );
        fs::write(
            out.join("src/v2_compiler_resolve.rs"),
            "pub fn repaired() {}\n",
        )
        .expect("repair");
        let repaired = build();
        assert!(
            repaired.status.success(),
            "{}",
            String::from_utf8_lossy(&repaired.stderr)
        );
    }

    #[test]
    fn extdeps_without_seed_stays_emitted() {
        assemble(
            "self_host",
            &[(
                "extdeps_communication_medium",
                "// emitted extdeps_communication_medium\n",
            )],
        );
    }

    #[test]
    fn dry_run_peripheral_emit_retain_holds() {
        assemble("self_host", &[("dry_run", "// emitted dry_run\n")]);
    }

    #[test]
    fn gunbc_product_closure_dep_emit_retained() {
        assemble(
            "name_resolve",
            &[(
                "gunbc_plans_md_helpers",
                "// emitted gunbc_plans_md_helpers\n",
            )],
        );
    }

    #[test]
    fn test_witness_closure_dep_emit_retained() {
        assemble(
            "emit",
            &[(
                "test_claim_materialization_ladder_witness",
                "// emitted test_claim_materialization_ladder_witness\n",
            )],
        );
    }

    fn refusal(prepare: impl FnOnce(&Path)) -> AssemblyError {
        let root = local_emit_compile_probe_root().expect("private assembly fixture");
        let out = root.join("out");
        let src = out.join("src");
        fs::create_dir_all(&src).expect("src");
        fs::write(src.join("v2_compiler_tokenize.rs"), "// entry\n").expect("entry");
        prepare(&out);
        let dag = entry_dag(&root, "01_tokenize", "v2.compiler.tokenize");
        assemble_seed_linked_closure(&out, &dag).unwrap_err()
    }

    /// RED, AND DISCRIMINATING FOR THE SWAP ITSELF. The manifest declares
    /// `src/not_a_routable_mod.rs`, no such file exists, and `lib.rs` NEVER NAMES IT -- so the
    /// retired `pub mod` scrape went green here. The refusal is evidence that the manifest is the
    /// authority now, not merely that some refusal survived.
    #[test]
    fn declared_member_missing_from_out_dir_is_typed_refused() {
        let err = refusal(|out| {
            fs::write(out.join("src/lib.rs"), "pub mod v2_compiler_tokenize;\n").expect("lib");
            write_population_manifest(
                out,
                &[
                    "src/lib.rs".to_string(),
                    "src/v2_compiler_tokenize.rs".to_string(),
                    "src/not_a_routable_mod.rs".to_string(),
                ],
            )
            .expect("manifest");
        });
        match err {
            AssemblyError::RefusedDeclaredMember {
                declared_path,
                reason,
            } => {
                assert_eq!(declared_path, "src/not_a_routable_mod.rs");
                assert!(reason.contains("missing from out_dir"));
            }
            other => panic!("expected RefusedDeclaredMember, got {other:?}"),
        }
    }

    /// One authority, so its ABSENCE is a refusal, never a fallback to `lib.rs` -- a good `lib.rs`
    /// with no manifest is exactly what the retired parse accepted.
    #[test]
    fn missing_population_manifest_is_typed_refused() {
        match refusal(|out| {
            fs::write(out.join("src/lib.rs"), "pub mod v2_compiler_tokenize;\n").expect("lib");
        }) {
            AssemblyError::MissingPopulationManifest { path } => {
                assert!(path.ends_with(emitted_population_manifest_basename()));
            }
            other => panic!("expected MissingPopulationManifest, got {other:?}"),
        }
    }

    /// A file at the manifest's path carrying no line under the manifest grammar is IGNORANCE,
    /// not an empty population: answering "nothing was declared, so nothing is missing" would be
    /// the absorbing fallback read in the narrowing direction (gunbc.design_argument::fail_closed).
    #[test]
    fn population_manifest_without_declared_lines_is_typed_refused() {
        match refusal(|out| {
            fs::write(
                out.join("src").join(emitted_population_manifest_basename()),
                "not a declared line\n",
            )
            .expect("manifest");
        }) {
            AssemblyError::EmptyPopulationManifest { path } => {
                assert!(path.ends_with(emitted_population_manifest_basename()));
            }
            other => panic!("expected EmptyPopulationManifest, got {other:?}"),
        }
    }
}
