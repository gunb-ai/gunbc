# Prediction: test.claim.callback_parameter_type_owner_module_witness

Date: 2026-12-25 (written before any repair was built; the repair is paper only)
Piece: a-callback-parameter-type-is-read-in-its-own-module
Witness file: dag/test/claim/callback_parameter_type_owner_module_witness.dag
17 `test fn` rows. Today's states come from three runs of main's programs with gunbc-33a1fc30a76
(the remote claim run and two local turns), all named at the bottom.

## What the repair promises, in both directions

newly ACCEPTED (refused today, accepted after; each refused only because the type name lost
its declaring module):

- a_callback_parameter_type_is_read_in_the_declaring_module
- a_function_type_in_a_record_field_is_read_in_the_declaring_module
- a_list_element_function_type_is_read_in_the_declaring_module
- the_declaring_modules_type_wins_over_a_callers_type_named_the_same
- a_container_inside_a_callback_parameter_is_read_in_the_declaring_module
- a_callback_parameter_type_is_the_callees_when_a_third_imported_module_declares_the_same_name
  (this one is newly accepted only if today's predicted refusal is what the run shows)

newly REFUSED (accepted today, refused after; exactly one in the witness):

- a_callers_own_field_is_refused_at_the_declaring_type
- a_field_of_the_third_module_is_refused_at_the_callees_callback_parameter
  (this one is newly refused only if today's predicted acceptance is what the run shows)

In the program sets, std and the corpus: no newly refused and no newly accepted program is
expected. Each one that does come needs its reason before it is accepted; a program that
lives today on the caller's own type of the same name, without a word, is the wrong kind of
quiet and its refusal is wanted, not a fault.

Reading behind this, per changed function: routing a function declaration through
qualified_projection_decl_node (src/v1/04_env.dag:861) and walking n.params in
settle_projected_reference_positions (src/v1/04_env.dag:722) and
qualify_decl_reference_positions (src/v1/04_env.dag:1033) can only answer EARLIER and with a
key that JOINS MORE - positions never visited before now get a DeclarationRef. The guard is
the excluded set from borrowed_generic_param_names (src/v1/04_env.dag:1022), which keeps a
callee's own type parameters and borrowed generic parameters out of resolution. The rows that
watch that guard are a_type_parameter_in_a_callbacks_position_stays_free,
a_type_parameter_of_the_callee_is_not_read_as_a_type_of_its_module, and the third-module pair.

## The rows

| # | row | expectation | today | after the repair |
|---|-----|-------------|-------|------------------|
| # | row | expectation | today | after the repair |
|---|-----|-------------|-------|------------------|
| 1 | a_callback_parameter_type_is_read_in_the_declaring_module | accepted | refused (fell) | accepted |
| 2 | the_same_callback_parameter_with_an_import_line_answers_the_same | accepted | accepted (held) | accepted |
| 3 | a_callback_return_type_is_read_in_the_declaring_module | accepted | accepted (held) | accepted |
| 4 | the_same_callback_return_with_an_import_line_answers_the_same | accepted | accepted (held) | accepted |
| 5 | a_function_type_in_a_record_field_is_read_in_the_declaring_module | accepted | refused (fell) | accepted |
| 6 | the_same_record_field_function_type_with_an_import_line_answers_the_same | accepted | accepted (held) | accepted |
| 7 | a_list_element_function_type_is_read_in_the_declaring_module | accepted | refused (fell) | accepted |
| 8 | the_same_list_element_function_type_with_an_import_line_answers_the_same | accepted | accepted (held) | accepted |
| 9 | a_field_the_declaring_type_lacks_is_refused_in_a_callback | refused | refused (held) | refused |
| 10 | a_wrong_record_in_a_function_typed_record_field_is_refused | refused | refused (held) | refused |
| 11 | the_declaring_modules_type_wins_over_a_callers_type_named_the_same | accepted | refused (fell) | accepted |
| 12 | a_callers_own_field_is_refused_at_the_declaring_type | refused | accepted (fell) | refused |
| 13 | a_callback_parameter_type_is_the_callees_when_a_third_imported_module_declares_the_same_name | accepted | refused (fell) - measured | accepted |
| 14 | a_field_of_the_third_module_is_refused_at_the_callees_callback_parameter | refused | refused (held) without the import line; ACCEPTED with it - measured | refused |
| 15 | a_type_parameter_in_a_callbacks_position_stays_free | accepted | accepted (held) | accepted |
| 16 | a_type_parameter_of_the_callee_is_not_read_as_a_type_of_its_module | accepted | accepted (held) | accepted |
| 17 | a_container_inside_a_callback_parameter_is_read_in_the_declaring_module | accepted | refused (fell) | accepted |

## What the pair measured on main, as information about main and never as the expectation

One turn with gunbc 33a1fc30a76338ef310aa9a364cf1fb1a3f56654 (sha256 a31dbdfd8dd6...),
log logs/cb-pair-turn.log, HEAD 9dbfe216e81e9de0e17108fa3c89945d78f1a7f7, porcelain 0 throughout:

- third_x, as it stands in the witness (no import line): refused, `no field 'x' on type 'T'` at pcb/b.dag:8:26.
- third_x, with `import pcb.c` added to module pcb.b: refused the same way, at pcb/b.dag:10:26. The line does not help it.
- third_z, no import line: refused, `no field 'z' on type 'T'` at pcb/b.dag:8:26 - it holds today, so it is not red on main.
- third_z, with `import pcb.c`: 0 blocking errors. With the module in scope the name is read in pcb.c after all.

That last line is why row 14 stays in the witness: it is the only row that shows the key joining an
imported module rather than merely losing the name. Refusing it after the repair is what distinguishes
"read in the callee's module" from "read in whichever module the caller happens to have in scope".
Expectations are untouched by these measurements: third_x accepted, third_z refused.

Rows 13 and 14 of the file are the key's own pair: module pcb.c declares `type T { z: Int }` and the
caller imports it and names `pcb.c.T` by full path in another function, while the callback
parameter of `pcb.a.each` needs `pcb.a.T`. The accepted row answers only if the name is read
in the callee's module; the refused row answers only if it is not read in the imported third
one. The two rows that carry the caller's own type of the same name
(the_declaring_modules_type_wins_over_a_callers_type_named_the_same,
a_callers_own_field_is_refused_at_the_declaring_type) are the same test one level closer, in
the caller's own module.

## Diagnostic text the witness will assert when the green half is written

Rows 9 and 12 (a_field_the_declaring_type_lacks_is_refused_in_a_callback,
a_callers_own_field_is_refused_at_the_declaring_type): class InternalError, subject text
`no field 'y' on type 'T'` - the leaf name, because type_node_label
(src/v1/04_infer.dag:14939) takes authored_name_at (src/v1/00_core.dag:1090), the source text
at the node's ident_span, and that node is the one authored in pcb/a.dag; the repair carries a
DeclarationRef and rewrites no name and no span. Row 9 shows that exact text today, so the
text is not expected to move; if the green half shows a different text, that is a finding.

Row 10 (a_wrong_record_in_a_function_typed_record_field_is_refused), read off today, two
blocking diagnostics: class TypeMismatch, text `type mismatch: expected 'Product(Handler)',
got 'Product(T)'`, and class DeclaredTypeNotInhabited, text `value does not inhabit its
declared type at the direct call argument for parameter 'h': declared 'Primitive(Handler)',
produced 'Product(T)'`. Class names from src/v1/00_core.dag:540 and :250/:599/:754.

## Evidence behind "today"

- Remote claim run on main, 17 rows as they were then (rows 10 ret_bool and 12 list_wrong
  still included, third_* not yet written): 9 HELD, 8 DID-NOT-HOLD, 0 UNOBSERVED, receipt
  .gunbc-remote-receipts/receipt-38132-0, snapshot_commit cb1f44029d7759233b42979f081a4fe138ab5c12.
  Fell (8): a_callback_parameter_type_is_read_in_the_declaring_module,
  a_function_type_in_a_record_field_is_read_in_the_declaring_module,
  a_list_element_function_type_is_read_in_the_declaring_module,
  the_declaring_modules_type_wins_over_a_callers_type_named_the_same,
  a_container_inside_a_callback_parameter_is_read_in_the_declaring_module,
  a_callers_own_field_is_refused_at_the_declaring_type,
  and the two rows that have since left (a_callback_returning_a_bool_where_the_named_type_is_required_is_refused,
  a_wrong_record_in_a_list_element_of_a_function_type_is_refused).
- Local turn with gunbc 33a1fc30a76338ef310aa9a364cf1fb1a3f56654
  (sha256 a31dbdfd8dd6164bfd5645cdf8731e16a92d98c062cbee3575de496a7e871819), log
  logs/cb-eight-turn.log: the two-module programs of rows 1, 2, 9, the leaving ret_bool row,
  the record-field row, a_callers_own_field_is_refused_at_the_declaring_type and the import
  form of ret_bool - rc and every diagnostic line in that log.
- The two rows that left this witness (a callback's result judged against its declared type;
  a list element judged at its element type) are not promised by this piece and are not in
  this table.
