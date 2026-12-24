#!/usr/bin/env bash
# Probe programs for the new rows (P1-1..P2), folders under the scratch worktree so the
# built trial binary can compile them locally. Bodies mirror the witness rows to be written.
set -uo pipefail
T=/home/briansrls/.worktrees/gunbc/keen-stag-546-eqtrial
P=$T/trial_programs
B=$T/trial_bodies
mkdir -p $B

cat > $B/opt_hard_vs_hard <<'EOF'
data left_value: Tagged<@K@.Hard?> = Tagged { legal_name: "left" }

data right_value: Tagged<@K@.Hard> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/opt_two_optionals_different_markers <<'EOF'
data left_value: Tagged<@K@.Soft?> = Tagged { legal_name: "left" }

data right_value: Tagged<@K@.Hard?> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/opt_two_optionals_same_marker <<'EOF'
data left_value: Tagged<@K@.Hard?> = Tagged { legal_name: "left" }

data right_value: Tagged<@K@.Hard?> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/marker_vs_kernel <<'EOF'
data left_value: Tagged<@K@.Hard> = Tagged { legal_name: "left" }

data right_value: Tagged<Int> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/hard_alias_soft_swapped <<'EOF'
type Hard

type HardAlias = Hard

data left_value: Tagged<@K@.Soft> = Tagged { legal_name: "left" }

data right_value: Tagged<HardAlias> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/marker_with_function_argument <<'EOF'
type Mark<D>

data left_value: Tagged<Mark<fn(Int) -> Int>> = Tagged { legal_name: "left" }

data right_value: Tagged<Mark<fn(Int) -> Int>> = Tagged { legal_name: "right" }

fn agree() -> Bool {
  left_value == right_value
}
EOF
cat > $B/sum_alias_of_marker <<'EOF'
type Hard

type HardAlias = Hard

fn agree(left: Boxed<HardAlias>, right: Boxed<@K@.Soft>) -> Bool {
  left == right
}
EOF
cat > $B/sum_shared_last_name <<'EOF'
fn agree(left: Boxed<eqh_marker.a.kinds.Duplicate>, right: Boxed<eqh_marker.z.kinds.Duplicate>) -> Bool {
  left == right
}
EOF

mk() { # name order body container
  local name=$1 order=$2 body=$3 container=${4:-record}
  rm -rf $P/$name
  mkdir -p $P/$name/eqh_marker/$order $P/$name/eqh_marker
  printf 'module eqh_marker.%s.kinds\n\ntype Hard\n\ntype Soft\n\ntype Hardware\n\ntype Software\n\ntype Duplicate\n' "$order" > $P/$name/eqh_marker/$order/kinds.dag
  {
    printf 'module eqh_marker.case_%s\n\n' "$name"
    if [ "$container" = "sum" ]; then
      printf 'type Boxed<D> = Wrapped { value: D } | Bare\n\n'
    else
      printf 'type Tagged<D> {\n  legal_name: String\n}\n\n'
    fi
    sed -e "s|@K@|eqh_marker.$order.kinds|g" -e "s|eqh_marker_placeholder|eqh_marker.$order.kinds|g" $B/$body
  } > $P/$name/eqh_marker/case_$name.dag
}

mk opt_hard_vs_hard_a        a opt_hard_vs_hard
mk opt_hard_vs_hard_z        z opt_hard_vs_hard
mk opt_two_optionals_different_markers_a a opt_two_optionals_different_markers
mk opt_two_optionals_different_markers_z z opt_two_optionals_different_markers
mk opt_two_optionals_same_marker_a       a opt_two_optionals_same_marker
mk opt_two_optionals_same_marker_z       z opt_two_optionals_same_marker
mk marker_vs_kernel_a        a marker_vs_kernel
mk hard_alias_soft_swapped_a a hard_alias_soft_swapped
mk marker_with_function_argument_a a marker_with_function_argument
mk sum_alias_of_marker_a     a sum_alias_of_marker sum
mk sum_shared_last_name_a    a sum_shared_last_name sum
echo "== generated:"; ls $P | tr '\n' ' '; echo
echo "== sample (sum_alias_of_marker_a):"; cat $P/sum_alias_of_marker_a/eqh_marker/case_sum_alias_of_marker_a.dag
