//! Offline P5 review. Run at the repository root with a fresh output directory.
//! No dependencies, network operations, working-tree edits or live state reads.
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

const REGISTRY: &str = "dag/gunbc/fleet/fleet_host_identity.dag";
const PROPOSAL: &str = "dag/gunbc/fleet/machine_handle_proposal.dag";
type Changes = BTreeMap<String, String>;

fn git(root: &Path, args: &[&str], input: Option<&Path>) -> Vec<u8> {
    let mut cmd = Command::new("git");
    for (key, _) in env::vars_os() {
        if key.to_string_lossy().starts_with("GIT_") {
            cmd.env_remove(key);
        }
    }
    cmd.env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null");
    if let Some(path) = input {
        cmd.stdin(Stdio::from(fs::File::open(path).unwrap()));
    }
    let output = cmd.current_dir(root).args(args).output().unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output.stdout
}

fn opaque(value: &str) -> bool {
    value.len() == 11
        && value.starts_with("host-")
        && value[5..]
            .bytes()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

fn registry(text: &str) -> Changes {
    let mut rows = Changes::new();
    for line in text.lines().filter(|s| s.starts_with("data ")) {
        let (symbol, value) = line
            .strip_prefix("data ")
            .unwrap()
            .strip_suffix('"')
            .unwrap()
            .split_once(": product.host_identity.HostIdentity = \"")
            .unwrap();
        assert_eq!(
            symbol,
            format!(
                "operator_host_{}",
                value.strip_prefix("host-").unwrap_or(value)
            )
        );
        assert!(rows.insert(symbol.to_owned(), value.to_owned()).is_none());
    }
    assert_eq!(rows.len(), 19);
    rows
}

fn proposal(text: &str, rows: &Changes) -> Changes {
    let mut changes = Changes::new();
    let mut used: BTreeSet<_> = rows.values().map(String::as_str).collect();
    let body = text
        .split_once("data proposed_handle_changes: std.types.List<gunbc.fleet.machine_handle_migration.MachineHandleChange> = [")
        .unwrap()
        .1
        .trim()
        .strip_suffix(']')
        .unwrap();
    for line in body.trim().lines() {
        let (symbol, value) = line
            .trim()
            .strip_prefix("gunbc.fleet.machine_handle_migration.MachineHandleChange { original: gunbc.fleet.fleet_host_identity.")
            .unwrap()
            .strip_suffix("\" as product.host_identity.HostIdentity },")
            .unwrap()
            .split_once(", replacement: \"")
            .unwrap();
        assert!(
            opaque(value) && used.insert(value),
            "invalid or occupied key {value}"
        );
        assert!(
            !opaque(&rows[symbol])
                && changes
                    .insert(symbol.to_owned(), value.to_owned())
                    .is_none()
        );
    }
    assert_eq!(rows.values().filter(|v| !opaque(v)).count(), changes.len());
    changes
}

// Match identifiers, skipping quoted evidence and comments. Only a current
// declaration link into this exact module is eligible inside a string.
fn rewrite(path: &str, text: &str, changes: &Changes) -> String {
    if path == PROPOSAL {
        return "module gunbc.fleet.machine_handle_proposal\n\n\ndata proposed_handle_changes: std.types.List<gunbc.fleet.machine_handle_migration.MachineHandleChange> = []\n".into();
    }
    let mut out = String::new();
    let bytes = text.as_bytes();
    let mut pos = 0;
    let mut start = 0;
    while pos < bytes.len() {
        let i = pos;
        match bytes[i] {
            b'/' if bytes.get(i + 1) == Some(&b'/') => {
                pos += text[i..].find('\n').unwrap_or(bytes.len() - i);
            }
            b'"' => {
                pos += 1;
                while bytes[pos] != b'"' {
                    pos += if bytes[pos] == b'\\' { 2 } else { 1 };
                }
                if text[..i].ends_with(
                    "decl_ref(module_path: \"gunbc.fleet.fleet_host_identity\", decl_name: ",
                ) {
                    if let Some(value) = changes.get(&text[i + 1..pos]) {
                        out.push_str(&text[start..i + 1]);
                        out.push_str(&format!("operator_host_{}", &value[5..]));
                        start = pos;
                    }
                }
                pos += 1;
            }
            c if c.is_ascii_alphanumeric() || c == b'_' => {
                while pos < bytes.len()
                    && (bytes[pos].is_ascii_alphanumeric() || bytes[pos] == b'_')
                {
                    pos += 1;
                }
                if let Some(value) = changes.get(&text[i..pos]) {
                    out.push_str(&text[start..i]);
                    out.push_str(&format!("operator_host_{}", &value[5..]));
                    if path == REGISTRY {
                        pos += text[pos..].find('\n').unwrap_or(bytes.len() - pos);
                        out.push_str(&format!(
                            ": product.host_identity.HostIdentity = \"{value}\""
                        ));
                    }
                    start = pos;
                }
            }
            _ => pos += 1,
        }
    }
    out.push_str(&text[start..]);
    out
}

fn main() {
    let out = PathBuf::from(env::args_os().nth(1).expect("supply a fresh directory"));
    fs::create_dir(&out).unwrap();
    let root = Path::new(".");
    let head = String::from_utf8(git(root, &["rev-parse", "HEAD"], None)).unwrap();
    let head = head.trim();
    let read = |path: &str| {
        String::from_utf8(git(root, &["show", &format!("{head}:{path}")], None)).unwrap()
    };
    let rows = registry(&read(REGISTRY));
    let changes = proposal(&read(PROPOSAL), &rows);
    if changes.is_empty() {
        assert!(rows.values().all(|v| opaque(v)));
        println!(
            "{head}: all {} handles opaque, no remaining proposals",
            rows.len()
        );
        return;
    }
    let pattern = format!(
        r"\b({})\b",
        changes.keys().cloned().collect::<Vec<_>>().join("|")
    );
    let paths = git(
        root,
        &["grep", "-l", "-E", &pattern, head, "--", "*.dag"],
        None,
    );
    let list = out.join("inputs");
    fs::write(&list, &paths).unwrap();
    let data = git(root, &["cat-file", "--batch"], Some(&list));
    let mut remaining = data.as_slice();
    let scratch = out.join("scratch");
    fs::create_dir(&scratch).unwrap();
    git(&scratch, &["init", "-q"], None);
    let mut files = Vec::new();
    for line in std::str::from_utf8(&paths).unwrap().lines() {
        let path = line.strip_prefix(&format!("{head}:")).unwrap();
        assert!(Path::new(path)
            .components()
            .all(|part| matches!(part, std::path::Component::Normal(_))));
        let end = remaining.iter().position(|b| *b == b'\n').unwrap();
        let header = std::str::from_utf8(&remaining[..end]).unwrap();
        let size: usize = header.split_once(" blob ").unwrap().1.parse().unwrap();
        let original = std::str::from_utf8(&remaining[end + 1..end + 1 + size]).unwrap();
        remaining = &remaining[end + size + 2..];
        let candidate = rewrite(path, original, &changes);
        if candidate == original {
            continue;
        }
        if path == REGISTRY {
            let keys = registry(&candidate);
            assert!(keys.values().all(|s| opaque(s)));
            for (symbol, old) in &rows {
                let expected = changes.get(symbol).unwrap_or(old);
                assert_eq!(
                    &keys[&format!("operator_host_{}", &expected[5..])],
                    expected
                );
            }
        }
        let file = scratch.join(path);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, original).unwrap();
        files.push((file, original, candidate));
    }
    assert!(
        remaining.is_empty() && scratch.join(REGISTRY).exists() && scratch.join(PROPOSAL).exists()
    );
    git(&scratch, &["add", "-f", "."], None);
    for (file, _, candidate) in &files {
        fs::write(file, candidate).unwrap();
    }
    let patch = out.join("candidate.patch");
    fs::write(
        &patch,
        git(&scratch, &["diff", "--binary", "--no-ext-diff"], None),
    )
    .unwrap();
    for reverse in [true, false, true] {
        let args: &[&str] = if reverse {
            &["apply", "-R", "-"]
        } else {
            &["apply", "-"]
        };
        git(&scratch, args, Some(&patch));
        for (file, original, candidate) in &files {
            let expected = if reverse {
                *original
            } else {
                candidate.as_str()
            };
            assert!(
                fs::read(file).unwrap() == expected.as_bytes(),
                "mismatch: {file:?}"
            );
        }
    }
    println!(
        "{head}: {} files, {} proposals, byte-exact inverse, forward and inverse verified",
        files.len(),
        changes.len()
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserve_evidence_and_longer_identifiers() {
        let changes = Changes::from([("operator_host_x".into(), "host-123abc".into())]);
        let keep = r#"operator_host_x_other "history \"operator_host_x\"" "operator_host_x""#;
        let link = r#"decl_ref(module_path: "gunbc.fleet.fleet_host_identity", decl_name: "#;
        assert_eq!(
            rewrite(
                "sample",
                &format!("operator_host_x {keep} {link}\"operator_host_x\")"),
                &changes
            ),
            format!("operator_host_123abc {keep} {link}\"operator_host_123abc\")")
        );
    }
    #[test]
    fn refuse_duplicate_missing_malformed_or_occupied_keys() {
        let rows = Changes::from([
            ("operator_host_a".into(), "a".into()),
            ("operator_host_b".into(), "b".into()),
            ("operator_host_111111".into(), "host-111111".into()),
        ]);
        let input = r#"data proposed_handle_changes: std.types.List<gunbc.fleet.machine_handle_migration.MachineHandleChange> = [
  gunbc.fleet.machine_handle_migration.MachineHandleChange { original: gunbc.fleet.fleet_host_identity.operator_host_a, replacement: "host-123456" as product.host_identity.HostIdentity },
  gunbc.fleet.machine_handle_migration.MachineHandleChange { original: gunbc.fleet.fleet_host_identity.operator_host_b, replacement: "host-654321" as product.host_identity.HostIdentity },
]"#;
        let changes = proposal(input, &rows);
        let (first, value) = changes.first_key_value().unwrap();
        let (second, other) = changes.last_key_value().unwrap();
        let occupied = rows.values().find(|v| opaque(v)).unwrap();
        for bad in [
            input.replace(first, second),
            input.replace(value, other),
            input.replace(value, occupied),
            input.replace(value, "host-XYZ"),
            input
                .lines()
                .filter(|line| !line.contains(value))
                .collect::<Vec<_>>()
                .join("\n"),
        ] {
            assert!(std::panic::catch_unwind(|| proposal(&bad, &rows)).is_err());
        }
    }
}
