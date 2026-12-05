//! PROBE (caveat 3): drive the existing v1.tests.claim.carrier_realization_census over the
//! kernel-spelling-alias fixture and record, for the `fx.shadow.Bool` parameter position, the
//! `recorded_declaration` column (whether the reference node carries its resolved declaration) and
//! the legacy vs authority divergence. NO host effect on the compiler -- this only reads the
//! existing pure census and writes the receipt to a /tmp file for inspection. NOT a committed
//! claim; a measurement probe.

use v1_compiler::v1_compiler_compile::SourceFile;
use v1_compiler::v1_tests_claim_carrier_realization_census::typed_census_from_sources;

use crate::helpers::{resolve_imports_transitively, workspace_root};

/// Ruling-3 pre-count: run the census over the std closures (nat, integer, algebra, float,
/// machine_constraints) plus self-host, and dump every row to /tmp/sk11/census_<name>.txt so the
/// flip population (non-home declaration carrying a kernel-spelled leaf) and the
/// DeclarationIdentityAbsent population can be classified. This is a MEASUREMENT probe, not a claim.
#[test]
fn census_over_std_closures() {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    std::fs::create_dir_all("/tmp/sk11").expect("mkdir");
    let closures = [
        "nat", "integer", "algebra", "float", "machine_constraints",
    ];
    let mut summary = String::new();
    for name in closures {
        let entry = format!("dag/std/{name}.dag");
        let content = match std::fs::read_to_string(&entry) {
            Ok(c) => c,
            Err(e) => { summary.push_str(&format!("{name}: READ-ERR {e}\n")); continue; }
        };
        let sources = resolve_imports_transitively(&entry, &content);
        let receipt = typed_census_from_sources(std::rc::Rc::new(sources.into()));
        std::fs::write(format!("/tmp/sk11/census_{name}.txt"), &receipt).expect("write");
        let rows: Vec<&str> = receipt.lines().skip(1).filter(|l| !l.is_empty()).collect();
        let refused = receipt.starts_with("REFUSED");
        summary.push_str(&format!("{name}: refused={refused} rows={}\n", rows.len()));
    }
    // Self-host: the compiler's own main entry, only when affordable (opt in via SK_SELFHOST=1).
    if std::env::var("SK_SELFHOST").is_ok() {
    let selfhost_entries = ["src/v1/05_emit_rust.dag", "src/v1/04_infer.dag"];
    for entry in selfhost_entries {
        if let Ok(content) = std::fs::read_to_string(entry) {
            let sources = resolve_imports_transitively(entry, &content);
            let receipt = typed_census_from_sources(std::rc::Rc::new(sources.into()));
            let slug = entry.replace('/', "_").replace(".dag", "");
            std::fs::write(format!("/tmp/sk11/census_{slug}.txt"), &receipt).expect("write");
            let rows: Vec<&str> = receipt.lines().skip(1).filter(|l| !l.is_empty()).collect();
            summary.push_str(&format!("{entry}: refused={} rows={}\n", receipt.starts_with("REFUSED"), rows.len()));
        }
    }
    }
    std::fs::write("/tmp/sk11/census_summary.txt", &summary).expect("write summary");
    println!("CENSUS_SUMMARY\n{summary}");
    assert!(true);
}

const FX_SHADOW: &str = "module fx.shadow\n\ntype Bool = IsTrue | IsFalse\n\ntype Pair = Pair { l: Int, r: Int }\ntype BoolRec = Pair\n";
const FX_CLIENT: &str = "module fx.client\n\nfn use_shadow(b: fx.shadow.Bool) -> fx.shadow.Bool { b }\nfn use_pair(x: fx.shadow.BoolRec) -> fx.shadow.BoolRec { x }\nfn use_kernel(b: Bool) -> Bool { b }\nfn use_home(b: std.types.Bool) -> std.types.Bool { b }\n";

#[test]
fn census_probe_records_shadow_bool_param() {
    let sources = vec![
        std::rc::Rc::new(SourceFile { path: "fixtures/kq_probe/fx_shadow.dag".to_string(), content: FX_SHADOW.to_string() }),
        std::rc::Rc::new(SourceFile { path: "fixtures/kq_probe/fx_client.dag".to_string(), content: FX_CLIENT.to_string() }),
    ];
    let receipt = typed_census_from_sources(std::rc::Rc::new(sources.into()));
    // Write the whole receipt for inspection.
    std::fs::write("/tmp/sk11/census_probe.txt", &receipt).expect("write receipt");
    assert!(
        !receipt.starts_with("REFUSED"),
        "the census must compile the fixture; got: {receipt}"
    );
    // The header line lists the column names; keep it so indices are interpretable.
    let header = receipt.lines().next().unwrap_or("").to_string();
    std::fs::write("/tmp/sk11/census_probe_header.txt", &header).expect("write header");
    println!("CENSUS_HEADER\t{header}");
    for line in receipt.lines().skip(1) {
        if line.contains("fx.shadow.Bool") || line.contains("use_shadow") || line.contains("std.types.Bool") {
            println!("CENSUS_ROW\t{line}");
        }
    }
}
