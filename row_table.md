## kernel-value witness table @ 5e2072f983a
Reading key: main = accepted today; new = by reading the repaired source. A hole row EXPECTS refusal: main DID-NOT-HOLD -> repaired HELD.

Arms of the repaired NamesDeclaration path, in order: home(candidate_names) / cast(candidate_names) [holds_home gate, kernel-row spelling or refinement_cast_rules.to_declaration] / text_cross / refinement_rhs -> re-ask peeled base / settled_type: head is Compose or std.types.Optional -> re-ask first argument, else home+cast on settled.head once more, else true / settled Absent -> alias_rhs -> re-ask rhs, else true. Kernel-value-not-actual, Arrow, IsTypeVariable, caret candidate list ["Symbol","String"], depth>=16 -> true.

| family | rows | main | new | arm |
|---|---|---|---|---|
| kernel at foreign record, full path | arg_full_{string,int,bool}, ret_full_{string,int}, field_full_bool, let_full_int, callee_full_string | accepted (DID-NOT-HOLD) | refused | settled head k.a.Row not a home/cast -> true |
| same, imported short | arg_import_string, ret_import_string, field_import_bool, let_import_int | refused (HELD) | refused | same arm |
| kernel at k.a.Row? (full) | opt_declared_full_int_at_named_row_optional | accepted (DID-NOT-HOLD) | refused | optional no longer bypassed -> Optional asks element k.a.Row -> not home -> true |
| kernel at user's own same-named type | name_match_{string,int,bool}_full_at_user_named_*, name_match_{string,int,bool}_import_* | accepted (DID-NOT-HOLD) | refused | settled head is the user's declaration, not a home -> true (last-segment arm gone) |
| opaque foreign type | opaque_{string,int}_full/import_at_token, opaque_named_string, alias_of_opaque_string | accepted (DID-NOT-HOLD) | refused | self leaf: no home, no cast; settle self-loop -> settled Absent -> alias rhs own leaf -> re-ask -> no home -> true (depth bound at worst) |
| opaque k.a.Int (kernel name), foreign Bool record | NEW: opaque_int_named_kernel_full, opaque_int_named_kernel_import, foreign_bool_record_full, foreign_bool_record_import (fixture test.fixture.kernel_home_foreign_bool) | accepted | refused | settled head names "Int"/"Bool" but is not a row home; the name compare is gone, record arm -> true |
| carrier-name alias | carrier_named_user_list_int | accepted (DID-NOT-HOLD) | refused | settled head k.a.List not a home -> true |
| one-field record | wrap_one_field_record_int_full | accepted (DID-NOT-HOLD) | refused | settled head not home -> true |
| wrap imported short | wrap_one_field_record_int_import | refused (HELD) | refused | unchanged, recorded |
| refinement over another base | refine_other_base_string_at_refined_int | refused (HELD) | refused | refinement -> base Int -> home(Int row) -> false only for Int actuals |
| refinement over the actual's own type, full | NEW: int_at_refinement_over_int_full | accepted | accepted | refinement_rhs -> peeled base Int -> home -> false |
| refinement over a user's Int | NEW: int_at_refinement_over_k_a_int | accepted? (record) | refused | base's declaration k.a.Int is not a home -> true |
| kernel at kernel home, full path | arg/ret/field/let_kernel_*_compiles, home_std_bool_* | accepted (HELD) | accepted | home(candidate) on std.types.Bool etc. |
| bare kernel formal | exc_cast_int_at_bare_float_compiles | accepted (HELD) | accepted | IsKernelType -> kernel_kernel_formal_is_mismatch -> dag_can_cast |
| alias to kernel grounded carrier | exc_alias_bool_at_kernel_grounded_alias_compiles | accepted (HELD) | accepted | settled head = the home -> home -> false |
| caret at String (bare) | exc_caret_symbol_at_string_compiles | accepted (HELD) | accepted | candidates ["Symbol","String"]; bare String -> IsKernelType arm |
| caret at v2.std.node.Symbol | NEW: caret_at_symbol_full_arg, _field, _return | accepted | accepted | home(candidate "Symbol") -> false |
| caret at k.a.String | NEW: caret_at_foreign_string | accepted (DID-NOT-HOLD) | refused | neither Symbol nor String home -> settled head not home -> true |
| Int at std.float.Float | NEW: int_at_std_float_float_arg, _return | accepted | accepted | holds_home(std.float.Float) + kernel row "Float" -> dag_can_cast(Int,Float) |
| Int at std.nat.Nat / std.integer.UInt | NEW: int_at_nat_arg, _return, int_at_uint_arg | accepted | accepted | refinement_cast_rules to_declaration std.nat.Nat (identity) |
| Int at UInt8/Int64 | NEW: int_at_uint8_arg, int_at_int64_arg | accepted | accepted | settled head Compose -> re-ask first argument by identity -> ... -> Nat home/cast |
| String at std.algebra.FreeMonoid<Char> | NEW: string_at_freemonoid_char_full | accepted | accepted | text_cross (text rule), not the cast table |
| bare-kernel alias, one and two steps | NEW: string_at_alias_to_name_full (type A = Name; type Name = String) | accepted | accepted | settled Absent -> alias rhs -> re-ask -> String home |
| opaque alias to std home | NEW: bool_at_mybool_std_types_bool_full | accepted | accepted | settled head = std.types.Bool -> home -> false |
| empty-name formal | NEW: kernel_at_empty_named_formal (records today's answer) | accepted | refused | reading answers Unidentified -> true. Population trial lists any right program caught |
| list, literal [1] at foreign element | list_literal_one_full_at_named_list | accepted (DID-NOT-HOLD) | refused | infer_list_literal_element (guard dropped) -> element k.a.Row -> not home -> true |
| list, [n] at foreign element | list_literal_n_full_at_named_list | accepted (DID-NOT-HOLD) | refused | container head compares to the same kernel carrier "List" -> element through the repaired fn -> true |
| list, List<Int> parameter at List<k.a.Row> | list_param_full_at_named_list | accepted (DID-NOT-HOLD) | refused | same arm |
| list right twins | list_literal_one_right, list_literal_n_right, list_param_right | accepted (HELD) | accepted | element Int at List<Int> -> home |
| list imported-short control | list_param_import_control_refused, list_literal_import_control_refused | refused (HELD) | refused | unchanged, recorded |
| list at own kernel element, full path | NEW: int_at_std_types_list_int_full | accepted | accepted | settled head std.types.List: home(std.types.List) under spelling List -> false |
| kernel at parameterized foreign head | NEW: int_at_k_a_box_int_full, int_at_std_types_list_int_wrong? , string_at_map_string_int_full | accepted? (record) | refused | settled head not a home, not Compose/Optional -> home+cast once more -> true |
| optional at required / right optionals | opt_value_full_int_optional_at_named_row, opt_kernel_int_at_int_optional_compiles | accepted (HELD) | accepted | Optional -> element Int -> home |
| callee right twin | callee_kernel_int_at_int_compiles | accepted (HELD) | accepted | home |
