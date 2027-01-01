use crate::helpers::{resolve_one, source_file};
use std::rc::Rc;

use v1_compiler::v1_compiler_compile::compile_to_resolved;
use v1_compiler::v1_std_core::{
    diagnostic_disposition, diagnostic_to_message, diagnostic_to_span, source_text_at,
    CompilerDiagnostic, DiagnosticGateDisposition,
};

// THE FLOOR (gunbc.design_argument::guarantee_ladder): a value inhabits its DECLARED type, and the values a type name admits are fixed
// by the shape that name declares. A name declaring a coproduct carries NO record constructor, so
// `Union { field: ... }` names a value no type inhabits --- whatever the fields, wherever the
// literal stands.
//
// WHAT SLIPPED: extdeps.systemd.systemd_run `SystemdRunProperty` was a record until #13942 turned
// it into the union `NamedUnitSetting { property: ExecStopProperty, value: String } |
// EmptyCapabilityBoundingSet`. #14149, green on its own base, then wrote the OLD record shape
// `SystemdRunProperty { property: ..., value: ... }`; the seed typechecker accepted it at authoring
// and main refused only at EVAL (`//gunbc/instruments:compute-run-unit-cold`, run 38905139153,
// 'non-exhaustive pattern match'). The reason it was accepted is that `record_lit_expected_fields`
// reads the union's CHILD VARIANTS as the field list, so the field walk could only ever ask "is
// this field in the union of the variants' fields" --- a question with no answer to the real one,
// "does this name have a record constructor at all". So the refusal is taken off the resolved
// declaration, at the literal's name span, BEFORE the field walk, and it is prepended into the
// diagnostic concat rather than returned early (an early return absorbs the later TypeMismatch the
// stop-observation witness claims --- the fail-open gunbc.design_argument::fail_closed refuses).

// The positive record, alias and variant controls now check the emitted functions in
// test.claim.record_literal_names_a_union_type_refusal_witness. This seed check also reads
// each span from the source index and checks the message an author sees.
// The union mirrors #13942's SystemdRunProperty shape exactly (Zz-prefixed so no corpus name
// collides): one arm carrying two fields, one arm carrying none.
const UNION_DECL: &str = "module zz_union_probe\n\
     type ZzA { x: Int }\n\
     type ZzU = ZzNamed { property: ZzA, value: Int } | ZzEmpty\n";

fn union_refusal(path: &str, source: &str, written: &str) -> String {
    let r = resolve_one(path, source);
    let found: Vec<_> = r
        .diagnostics
        .iter()
        .filter(|d| {
            matches!(
                *d.diagnostic,
                CompilerDiagnostic::TypeNameCarriesNoRecordConstructor { .. }
            )
        })
        .collect();
    let [row] = found.as_slice() else {
        panic!("{path} expected one union refusal, got {:?}", r.diagnostics)
    };
    let diagnostic = &row.diagnostic;
    let index = r.source_indices.get(path).expect("fixture source index");
    assert_eq!(
        source_text_at(index.clone(), diagnostic_to_span(diagnostic.clone())),
        written,
        "{path}"
    );
    for d in [diagnostic, &r.diagnostics[0].diagnostic] {
        assert!(
            matches!(
                diagnostic_disposition(d.clone()).gate.as_ref(),
                DiagnosticGateDisposition::GateBlocking
            ),
            "{path} {d:?}"
        );
    }
    let message = diagnostic_to_message(diagnostic.clone());
    assert!(
        message.contains("ZzNamed") && message.contains("ZzEmpty"),
        "{path} {message}"
    );
    message
}

#[test]
fn record_literal_naming_a_union_type_refuses_at_every_position() {
    // Each position is one the specimen reached typecheck in: a data binding, a function return,
    // a List element (work_provider_local.dag's fixed site), and a call argument (the parameter
    // compute_run_unit_cold passes to the stop-observation site). All four were accepted before
    // this refusal existed, and the EVAL failure appeared pages away from the authoring.
    let cases = [
        (
            "zz_union_data.dag",
            "data zz_d: ZzU = ZzU { property: ZzA { x: 1 }, value: 2 }\n",
        ),
        (
            "zz_union_ret.dag",
            "fn zz_ret() -> ZzU { ZzU { property: ZzA { x: 1 }, value: 2 } }\n",
        ),
        (
            "zz_union_list.dag",
            "fn zz_props() -> List<ZzU> { [ZzU { property: ZzA { x: 1 }, value: 2 }] }\n",
        ),
        (
            "zz_union_call.dag",
            "fn zz_take(property: List<ZzU>) -> Int { 1 }\nfn zz_call() -> Int { zz_take(property: [ZzU { property: ZzA { x: 1 }, value: 2 }]) }\n",
        ),
    ];
    for (path, body) in cases {
        union_refusal(path, &format!("{UNION_DECL}{body}"), "ZzU");
    }
}

#[test]
fn refusal_does_not_depend_on_the_fields_written() {
    for (path, fields) in [
        ("zz_union_missing.dag", "property: ZzA { x: 1 }"),
        ("zz_union_bogus.dag", "not_a_field: 1"),
    ] {
        let source = format!("{UNION_DECL}fn zz_ret() -> ZzU {{ ZzU {{ {fields} }} }}\n");
        union_refusal(path, &source, "ZzU");
    }
}

#[test]
fn a_name_declaring_nothing_keeps_its_own_refusal() {
    // The new refusal must not swallow the unresolved-name diagnostic: an unknown name is a
    // different fact (no declaration to consult at all), located by a different rule.
    let unknown = resolve_one(
        "zz_union_unknown.dag",
        &format!("{UNION_DECL}fn zz_ret() -> Int {{ ZzNowhere {{ anything: 1 }} }}\n"),
    );
    assert!(
        !unknown.diagnostics.iter().any(|d| matches!(
            *d.diagnostic,
            CompilerDiagnostic::TypeNameCarriesNoRecordConstructor { .. }
        )),
        "{:?}",
        unknown.diagnostics
    );
    let messages: Vec<String> = unknown
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert!(
        messages.iter().any(|m| m.contains("ZzNowhere")),
        "the unresolved-name refusal must still be reported: {messages:?}"
    );
}

#[test]
fn an_aliased_union_name_refuses_and_names_its_variants() {
    // The specimen's own shape was reached through `type SystemdRunProperty` written directly, but
    // an author can name the union through an alias; the refusal reads the EXPANSION, so the
    // message lists the variants rather than the alias's opaque name.
    union_refusal(
        "zz_union_alias.dag",
        "module zz_union_alias\n\
         type ZzA { x: Int }\n\
         type ZzU = ZzNamed { property: ZzA, value: Int } | ZzEmpty\n\
         type ZzT = ZzU\n\
         fn f() -> ZzT { ZzT { property: ZzA { x: 1 }, value: 2 } }\n",
        "ZzT",
    );
}

#[test]
fn an_imported_variant_name_is_accepted_under_a_pool_collision() {
    // POSITIVE CONTROL FOR THE RESOLUTION, not for the shape. The refusal asks the question of the
    // declaration THIS module's binding chain resolves the head to; it must never ask it of the
    // corpus-wide pool. The witness that measured this (pre-fix, on main) is
    // dag/test/claim/workspace_commissioning_apply_readback_witness.dag: it constructs the ARM
    // UnitPropertyRead { value: status } of runner_microvm_slot_start's union
    // `type UnitPropertyReading = UnitPropertyRead { value: String } | UnitPropertyUnread {...}`,
    // with UnitPropertyRead imported BY NAME from that module --- and was refused, because the pool
    // independently declares `type UnitPropertyRead = UnitPropertyValue | UnitPropertyUnreadable` at
    // dag/gunbc/live_deploy/unit_standing.dag:39, a module the witness never imports. A lookup that
    // answers "is this name a union" from the bare global overlay turns every arm whose name
    // collides with an unrelated union elsewhere into a refusal.
    //
    // Only the first and third modules participate in the import. The
    // unrelated declaration in the second must have no effect on that lookup.
    let files = im::vector![
        source_file(
            // The arm's owner. The arm's authored name is UnitPropertyRead. Mirrors the real site's
            // shape: the union has one arm carrying a NESTED record field, so the field walk -- the
            // very code the refusal sits in front of -- is exercised on a legal construction.
            "zz_owner.dag",
            "module zz_owner\n\
                      type ZzTag { name: String }\n\
                      type UnitPropertyReading\n\
                      \x20 = UnitPropertyRead { value: String, tag: ZzTag }\n\
                      \x20 | UnitPropertyUnread { property: String, detail: String }\n",
        ),
        source_file(
            // The collision: a DIFFERENT union, authored under the arm's name, in a module the
            // consumer below never imports. Its variants are deliberately distinct so the refusal's
            // message would name THEM if the resolution ever reached this declaration.
            "zz_collision.dag",
            "module zz_collision\n\
                      type UnitPropertyRead\n\
                      \x20 = UnitPropertyValue { value: String }\n\
                      \x20 | UnitPropertyInvisible\n",
        ),
        source_file(
            // The arm, constructed in FIELD POSITION inside a record literal whose declared field type
            // is the union, and consumed by a match on that field -- the shape the real site uses
            // (SlotStartCompleted { exec_main_status: UnitPropertyRead { value: status }, .. } in
            // test.claim.workspace_commissioning_apply_readback_witness). Position matters: a
            // top-level `data x: Union = Arm { .. }` is settled by the expected-variant route before
            // this refusal runs, so an unnested fixture says nothing about resolution at all.
            //
            // WHAT THIS FIXTURE DOES AND DOES NOT ESTABLISH. It is a total-acceptance control: the
            // three-module program compiles with NO gate-blocking diagnostic, so no refusal --
            // this one or any other -- fires on a legal construction whose arm name collides with an
            // unrelated union elsewhere in the pool. It is NOT the evidence that the narrowed
            // resolution is what makes it pass: measured at this head, reverting record_lit_name_declares_union
            // to its pre-narrowing text (global pool lookup, no arm exemption) leaves this fixture
            // GREEN too. The pool overlay answers only for names bound nowhere in the chain, and the
            // whole-corpus index that made the real site resolve to the colliding union is not
            // reproducible from a three-module unit compile. The discrimination for that ruling is
            // the whole-corpus census: pre-narrowing it produced the 2 false refusals at
            // test.claim.workspace_commissioning_apply_readback_witness (PR body, Run 1), and at this
            // head it produces 0 (Run 3/4) -- same loader, same tree, opposite counts.
            "zz_consumer.dag",
            "module zz_consumer\nimport zz_owner { UnitPropertyReading, UnitPropertyRead, UnitPropertyUnread, ZzTag }\ntype ZzHolder { exec_main_status: UnitPropertyReading }\nfn read_exec(holder: ZzHolder) -> Bool {\n  match holder.exec_main_status {\n    UnitPropertyRead { value, tag } => value == \"running\"\n    UnitPropertyUnread { property, detail } => property == \"ExecMainStatus\"\n  }\n}\ndata zz_owner_status: Bool = read_exec(holder: ZzHolder { exec_main_status: UnitPropertyRead { value: \"running\", tag: ZzTag { name: \"s\" } } })\ndata zz_owner_unread: Bool = read_exec(holder: ZzHolder { exec_main_status: UnitPropertyUnread { property: \"ExecMainStatus\", detail: \"unreadable\" } })\n",
        ),
    ];
    let r = compile_to_resolved(Rc::new(files));
    for row in r.diagnostics.iter() {
        let message = diagnostic_to_message(row.diagnostic.clone());
        assert!(
            !matches!(
                diagnostic_disposition(row.diagnostic.clone()).gate.as_ref(),
                DiagnosticGateDisposition::GateBlocking
            ),
            "imported arm must compile under a name collision. {message}"
        );
        assert!(
            !message.contains("declares no record constructor"),
            "{message}"
        );
        assert!(
            !message.contains("UnitPropertyValue"),
            "found the unrelated union. {message}"
        );
    }
}

#[test]
fn the_refusal_message_says_what_it_says() {
    // The message is the repair instruction, so it is tested rather than eyeballed: it names the
    // type written, says the declaration carries no record constructor, and lists the variants
    // available. (A refusal that only said "type mismatch" sent the author to the EVAL error.)
    let message = union_refusal(
        "zz_union_msg.dag",
        &format!(
            "{UNION_DECL}fn zz_ret() -> ZzU {{ ZzU {{ property: ZzA {{ x: 1 }}, value: 2 }} }}\n"
        ),
        "ZzU",
    );
    for expected in [
        "record literal names 'ZzU'",
        "declares no record constructor",
        "[ZzNamed, ZzEmpty]",
        "construct one of its variants instead",
    ] {
        assert!(
            message.contains(expected),
            "missing {expected:?} in {message}"
        );
    }
}
