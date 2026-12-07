"""The claims `convert.py` refused, converted by hand -- kept executable so the migration is
reproducible from origin/main in one pass.

Each fix below is the same move the automated converter makes (fixture source and expected outcome
become a row, the claim keeps its identity), applied by hand because the claim wrapped the emit
check in a shape the converter refuses rather than guessing at:

  * test.claim.never_eliminator_witness::emitted_never_empty_enum_derive_roster_needs_no_variant
    bound the emitted text to a COMPUTED derive attribute (`let attr = ...`). A row has no statement
    position, so the attribute is spelled inline in `includes`. The claim's second conjunct,
    `!string_contains(s: attr, pattern: "Default")`, is carried by the row rather than kept as a
    second claim: the attribute is a required substring of the emitted text and `Default` a forbidden
    one, so if Default ever joins the roster the row refuses -- the same red the conjunct asserted.

  * test.claim.effectful_item_kind_collapse_witness, three claims that bundled a census verdict and
    an emit-check premise in one `census_verdict_all([...])`. The census half keeps the claim's
    identity (it is the layer-2 subject: compile_dag_diagnostic_census is out of scope here) and the
    emitted-text premise becomes its own row, named after the premise label. The two together assert
    exactly what the bundle did: the bundle's exit code was Pass iff both parts passed.

usage: hand_fixes.py [--apply] <repo-root>
"""
import re
import sys

ROW_MODULE = "gunbc.instruments.multi_module_compile_fixture"

NEVER = "dag/test/claim/never_eliminator_witness.dag"
EIK = "dag/test/claim/effectful_item_kind_collapse_witness.dag"

NEVER_OLD = """// Never is emitted as `enum Never {}` with phantom_opaque_carrier_derive_traits(). That roster
// must not include Default (or any derive that needs a variant); rustc would refuse the empty
// enum. compile_dag_rust_emit_check is a text oracle; the roster spelling is the build-facing
// control that would go red if Default joined the list used on this enum.
test fn emitted_never_empty_enum_derive_roster_needs_no_variant() -> Bool {
  let attr = rust_trait_derive_attr_from_traits(traits: phantom_opaque_carrier_derive_traits())
  !string_contains(s: attr, pattern: "Default")
    && compile_dag_rust_emit_check(
      never_emit_source,
      "src/std_error_primitives.rs",
      ["enum Never {}", attr],
      ["Default"]
    )
}"""

NEVER_NEW = """// Never is emitted as `enum Never {}` with phantom_opaque_carrier_derive_traits(). That roster
// must not include Default (or any derive that needs a variant); rustc would refuse the empty
// enum. The row is the text oracle now, and the roster spelling is the build-facing control: the
// derive attribute is one of the required substrings of the emitted text and `Default` is a
// forbidden one, so the row goes red -- a refusal on the emitted file -- if Default joins the list
// used on this enum. That is the same fact the deleted `!string_contains` conjunct asserted, so it
// is carried here rather than kept as a second claim.
test data emitted_never_empty_enum_derive_roster_needs_no_variant: CompileFixtureRow =
  row_with_emitted_text(
    single_module_fixture(inline_fixture_module(never_emit_source)),
    "src/std_error_primitives.rs",
    ["enum Never {}", rust_trait_derive_attr_from_traits(traits: phantom_opaque_carrier_derive_traits())],
    ["Default"]
  )"""

EIK_CASES = [
    ("an_effectful_tail_self_call_is_lowered_to_a_loop",
     "an_effectful_tail_self_call_emits_a_loop", "efr_tail_source", "src/efr_tail.rs",
     ["Ok(loop", "continue;", "net: &"], [".await"]),
    ("an_effectful_declaration_calling_a_pure_recursive_helper_is_admitted",
     "the_pure_helper_control_emits_its_resource_parameter", "efr_control_source",
     "src/efr_control.rs", ["net: &"], ["compile_error!"]),
    ("derived_effectful_tail_calls_share_the_loop_realization",
     "the_derived_tail_self_call_emits_a_loop", "efr_derived_tail_source",
     "src/efr_derived_tail.rs", ["Ok(loop", "continue;", "filesystem: &"], ["compile_error!"]),
]


def fix_never(text):
    if NEVER_NEW in text:
        return text
    assert text.count(NEVER_OLD) == 1, "never_eliminator conjunct not found verbatim"
    return text.replace(NEVER_OLD, NEVER_NEW)


def fix_eik(text):
    for claim, row, src, path, includes, excludes in EIK_CASES:
        if ("test data " + row) in text:
            continue
        pattern = re.compile(
            r"test fn " + claim + r"\(\) -> ProcessExit \{\n"
            r"  census_verdict_all\(\[\n"
            r"    eik_no_blocking\(source: " + src + r"\),\n"
            r"    census_premise\([^\n]*\n  \]\)\n\}\n")
        m = pattern.search(text)
        assert m, "eik bundle not found: " + claim
        inc = ", ".join('"%s"' % s for s in includes)
        exc = ", ".join('"%s"' % s for s in excludes)
        text = text[:m.start()] + (
            "// The emitted-text premise of this claim is now a runner-compiled row of its own:\n"
            "// `%s` below. The census half keeps this claim's identity; the emitted text is\n"
            "// compiled by `gunbc test` with the compiler under test.\n"
            "test fn %s() -> ProcessExit {\n  census_exit(eik_no_blocking(source: %s))\n}\n\n"
            "test data %s: CompileFixtureRow =\n"
            "  row_with_emitted_text(single_module_fixture(inline_fixture_module(%s)), \"%s\", [%s], [%s])\n"
            % (row, claim, src, row, src, path, inc, exc)) + text[m.end():]
    return text


E0308 = "dag/test/claim/e0308_mechanical_trio.dag"

# THE ONE NEGATED CHECK THAT IS NOT A REFUSAL. The converter reads `!compile_dag_rust_emit_check(...)`
# as "this compile is refused", which is what four of the five negated families in this corpus mean
# and what their own names say (`..._must_refuse`). This one is not: at the head its planted source
# COMPILES, and the check was false because the emitted text is the widened signature rather than the
# unit one. A refusal row over it goes did-not-hold (measured: it was the only verdict the whole move
# changed apart from claims this file names), so the row states the positive fact the negation was
# standing in for -- which is also what the file's own note asks for: "the vacuity objection ... is
# answered by the include list". Requiring the widened signature is what stops the row passing for
# the wrong reason on an emitted file that never mentions the subject.
E0308_OLD = (
    "test data red_planted_optional_return_refuses_unit_witness: CompileFixtureRow =\n"
    "  row_refused(single_module_fixture(inline_fixture_module("
    "e0308_unit_tail_planted_wrong_source())), \"src/e0308unitwrong.rs\")"
)
E0308_NEW = (
    "// THE PLANTED RED, AS A ROW -- an accepted arm, not a refusal. At the head this claim read\n"
    "// `!compile_dag_rust_emit_check(planted, \"src/e0308unitwrong.rs\", [unit signature,\n"
    "// optional tail], [widened signature])`, and the file's own note is why a plain inversion will\n"
    "// not do: the negated form is also satisfied by a compile that produced hard diagnostics, and\n"
    "// by an emitted file that never mentions the subject. The row states what the emitter MUST do\n"
    "// to the planted source -- widen the signature for the declared optional return -- and forbids\n"
    "// the unit signature the sibling requires of the correct source. Requiring the widened form is\n"
    "// what keeps it from passing for the wrong reason.\n"
    "test data red_planted_optional_return_refuses_unit_witness: CompileFixtureRow =\n"
    "  row_with_emitted_text(single_module_fixture(inline_fixture_module("
    "e0308_unit_tail_planted_wrong_source())), \"src/e0308unitwrong.rs\", "
    "[\"pub fn maybe_discard(flag: bool) -> Option\"], "
    "[\"pub fn maybe_discard(flag: bool) -> ()\"])"
)


def drop_unused_import(text, name):
    """Drop `name` from the row-module import block when nothing uses it any more."""
    if re.search(r"(?<![A-Za-z0-9_])" + re.escape(name) + r"[ \t]*\(", text):
        return text
    m = re.search(r"^import " + ROW_MODULE + r" \{", text, re.M)
    if not m:
        return text
    end = text.index("}", m.start())
    items = [x.strip() for x in text[m.end():end].split(",") if x.strip()]
    if name not in items:
        return text
    items.remove(name)
    return text[:m.end()] + "\n  " + ",\n  ".join(items) + "\n" + text[end:]


def fix_e0308(text):
    if E0308_NEW in text:
        return text
    assert text.count(E0308_OLD) == 1, "e0308 planted row not found verbatim"
    return drop_unused_import(text.replace(E0308_OLD, E0308_NEW), "row_refused")


def main():
    args = sys.argv[1:]
    apply_changes = args and args[0] == "--apply"
    if args and args[0] == "--apply":
        args = args[1:]
    root = args[0].rstrip("/")
    for rel, fn in ((NEVER, fix_never), (EIK, fix_eik), (E0308, fix_e0308)):
        path = root + "/" + rel
        text = open(path).read()
        fixed = fn(text)
        print("%s %s" % ("fixed" if fixed != text else "unchanged", rel))
        if apply_changes and fixed != text:
            open(path, "w").write(fixed)


main()
