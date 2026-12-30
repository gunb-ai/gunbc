//! Compare the authored partition's rendered crate files with the checkout.
//! Preserve the observations in render order, including the pre-write state
//! of files that the write operation installs.

use std::fs;
use std::io::ErrorKind;

use super::required_regen_host::boundary_outcome_from_declared_partition;
use super::workspace_root;

#[derive(Debug)]
pub struct RenderedBoundaryFile {
    pub path: String,
    pub disposition: BoundaryFileDisposition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundaryFileDisposition {
    /// The committed bytes are exactly what the authority renders.
    Matches,
    /// A file exists and its bytes are not what the authority renders — a hand edit, or
    /// an authority change whose projection was never installed.
    Drifted,
    /// No file at the path. A crate rostered but never written.
    Absent,
}

impl BoundaryFileDisposition {
    pub fn name(self) -> &'static str {
        match self {
            BoundaryFileDisposition::Matches => "matches",
            BoundaryFileDisposition::Drifted => "drifted",
            BoundaryFileDisposition::Absent => "absent",
        }
    }
}

#[derive(Debug)]
pub enum PartitionCrateBoundaryOutcome {
    CarrierRefused {
        cause: String,
    },
    Rendered {
        files: Vec<RenderedBoundaryFile>,
        written: usize,
    },
}

pub fn run_partition_crate_boundary(write: bool) -> PartitionCrateBoundaryOutcome {
    use PartitionCrateBoundaryOutcome::{CarrierRefused, Rendered};

    let workspace = workspace_root();
    let rendered = match boundary_outcome_from_declared_partition(&workspace) {
        Ok(files) => files,
        Err(cause) => return CarrierRefused { cause },
    };

    // Finish reading the population before installing anything. Only a missing
    // file admits creation. A failed observation must stop the operation.
    let mut files = Vec::with_capacity(rendered.len());
    for file in rendered.iter() {
        let disposition = match fs::read(workspace.join(&file.path)) {
            Ok(bytes) if bytes == file.content.as_bytes() => BoundaryFileDisposition::Matches,
            Ok(_) => BoundaryFileDisposition::Drifted,
            Err(e) if e.kind() == ErrorKind::NotFound => BoundaryFileDisposition::Absent,
            Err(e) => {
                return CarrierRefused {
                    cause: format!("read failed for {}: {e}", file.path),
                }
            }
        };
        files.push(RenderedBoundaryFile {
            path: file.path.clone(),
            disposition,
        });
    }

    let mut written = 0;
    if write {
        for (file, observation) in rendered.iter().zip(&files) {
            if observation.disposition == BoundaryFileDisposition::Matches {
                continue;
            }
            let target = workspace.join(&file.path);
            if let Some(parent) = target.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    return CarrierRefused {
                        cause: format!("create {}: {e}", parent.display()),
                    };
                }
            }
            if let Err(e) = fs::write(&target, &file.content) {
                return CarrierRefused {
                    cause: format!("write failed for {}: {e}", file.path),
                };
            }
            written += 1;
        }
    }
    Rendered { files, written }
}
