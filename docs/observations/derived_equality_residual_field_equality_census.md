# Census observation: derived_equality_residual_field_equality

Recorded 2026-12-08. Revision: 751bc2ed14fd6f4d036da15326bd6c3c1a31768e.
Binary identity: /cargo-target/release/gunbc sha256:8b9bdb3d6b28bee7655e964237bab12bc53048d5868aa33204daf171aa8ea328.
gunbc --version: gunbc 751bc2ed14fd6f4d036da15326bd6c3c1a31768e.

## Product 1: //gunbc/instruments:self-host

Command: `gunbc test '//gunbc/instruments:self-host'`

Receipt:
- closure=679a410505195794c8ed9ccc0c26db36bf530160a95a437014de66a65ba121b1
- binary=1365cec10ee855eca3b23ed5b2d412b33454e61578a2f63ec9cb94ed79626d76
- seed=9824f2711884164060be3c1cc97296896a6e49a9ea4a8b6eca4b501b9122222a
- exit_status=0 warning_count=0
- door_refusal_reason="tokenize_lex_e1_unrecognized_char"

Census: 210 structs/enums with #[derive(...PartialEq...)] directly containing Rc<Node>/Rc<Edge>/Rc<NodeOccurrence> field types. Map/Set with Rc<Node> as key: present in v2_compiler_infer.rs, v2_std_kind.rs.

## Product 2: //gunbc/instruments:v2-native-cli

Command: `env -u CARGO_TARGET_DIR gunbc test '//gunbc/instruments:v2-native-cli'`

Receipt:
- closure=1e09e3319448240f9ea2181283c2f3cafc4050e790475ecaabdb58324aa991b0
- binary=2619db2325e334fc08336396eddd079f244e57399adaabc1f86d74db7841345a
- seed=9824f2711884164060be3c1cc97296896a6e49a9ea4a8b6eca4b501b9122222a
- exit_status=0 warning_count=0
- door_exit_status=0 door_emitted_bytes=209 door_refusal_exit_status=2
- generation_one_executable=/tmp/v2-native-cli-gen-one-2619db2325e334fc08336396eddd079f244e57399adaabc1f86d74db7841345a

Census: 222 structs/enums with #[derive(...PartialEq...)] directly containing Rc<Node>/Rc<Edge>/Rc<NodeOccurrence> field types. Map/Set with Rc<Node>/Edge/NodeOccurrence as key: 156 occurrences across v2_compiler_infer.rs, v2_compiler_program_partition.rs, v2_std_kind.rs.

## Conclusion

The residual EXISTS in both emitted products. The derive-eligibility fixpoint (the drop's restoration trigger) has not been implemented. Both products build clean with PartialEq/Eq/Hash derived on types reaching routed equality declarations, and those types are used as Map/Set keys requiring Eq+Hash.

## Transitive closure (self-host product)

Computing the fixpoint over the emitted Rust's type-reference graph (seed = {Edge, Node, NodeOccurrence},
propagate: type T reaches if any Rc<FieldName> in its body references a reaching type):

- 569 types transitively reach a routed equality declaration
- 331 currently carry #[derive(...PartialEq...)]
- 63 already lack PartialEq (fn-field types correctly handled by close_fn_fields)
- 175 in the reaching set with derives not detected by the direct regex (multi-line attributes)

The direct-field census (210/222) is the lower bound; the fixpoint closure at emit time is authoritative.
