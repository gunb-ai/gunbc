#!/bin/bash
# still-cat-267 serial handoff chain for still-crab-611 (msg_37a6afb0 + manager ruling msg_83f7797d).
# Waits for the matrix to finish, then runs: H1 cat37, H4 partial (existing legs), H3 partial (stage+build+existing legs).
set -u
MAIN=/home/briansrls/.worktrees/gunbc/still-cat-267
PART=/home/briansrls/.worktrees/gunbc/still-cat-267-part
AB=/home/briansrls/.worktrees/gunbc/still-cat-267-ab
H1T=/home/briansrls/.worktrees/gunbc/still-cat-267-h1
H3T=/home/briansrls/.worktrees/gunbc/still-cat-267-h3
HOST=$(hostname)

run_legs() { # $1 tree $2 driver $3 entry $4 headlabel $5 rowsfile $6 outprefix  then legs...
  local TREE=$1 DRIVER=$2 ENTRY=$3 HEADL=$4 ROWS=$5 OPRE=$6; shift 6
  local DSHA=$(sha256sum "$DRIVER" | cut -d' ' -f1)
  [ -f "$ROWS" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload1,5,15\tdriver_sha256\thost" >> "$ROWS"
  cd "$TREE" || return 1
  export GUNBC_ROOT=$TREE
  for L in "$@"; do
    local TS=$(date -u +%Y-%m-%dT%H:%M:%SZ)
    local MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    local LOAD=$(cut -d' ' -f1-3 /proc/loadavg | tr ' ' ',')
    local T0=$(date +%s)
    ( ulimit -v 22500000; timeout 3000 "$DRIVER" run --source-root dag --source-root src/v2 --entry "$ENTRY" --function "$L" > "${OPRE}_${L}.out" 2>&1 ) &
    local LP=$!
    local PEAK=0
    while kill -0 $LP 2>/dev/null; do
      for p in $(pgrep -x gunbc); do
        local R=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null)
        [ -n "$R" ] && [ "$R" -gt "$PEAK" ] 2>/dev/null && PEAK=$R
      done
      sleep 10
    done
    wait $LP; local RC=$?
    local T1=$(date +%s)
    echo -e "$TS\t$HEADL\t$L\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\t$HOST" >> "$ROWS"
  done
}

# 0) wait for matrix
while [ ! -f "$PART/tmp_matrix_done" ]; do sleep 60; done

# 1) H1 cat37 at 3cce3733643
NAMES="occurrence_transport_agreeing_clone_coalesces occurrence_transport_agreeing_slot_twin occurrence_transport_anchor_correspondence_twin occurrence_transport_anchor_misassignment_control occurrence_transport_authored_declaration_twin_accepts occurrence_transport_authored_identity_survives_lowering occurrence_transport_bearer_chain_order_refuses occurrence_transport_bearer_chain_order_twin_projects occurrence_transport_bearer_inconsistent_chains_refuse occurrence_transport_bearer_positive_id_twin occurrence_transport_bearer_role_refusals occurrence_transport_bearer_single_chain_projects occurrence_transport_bearer_zero_id_refuses occurrence_transport_binder_rule_present_excludes occurrence_transport_binder_rule_removed_admits occurrence_transport_clause_d_established occurrence_transport_coalesce_containment_order_refuses occurrence_transport_coalesce_containment_order_twin occurrence_transport_collapse_control_refuses occurrence_transport_disagreeing_clones_refuse_validator occurrence_transport_disagreeing_slot_control occurrence_transport_full_route_let_binder_role_read occurrence_transport_initializer_does_not_see_own_binder occurrence_transport_kind_call_head_ref_route_gap occurrence_transport_kind_fn_literal_route_gap occurrence_transport_kind_lambda_param_not_exposure_mediated occurrence_transport_kind_param_body_read_binds occurrence_transport_kind_param_row_fact_absent occurrence_transport_kind_param_two_params_bind occurrence_transport_mint_disagrees_refuses occurrence_transport_mint_skip_agrees_twin occurrence_transport_missing_authored_declaration_refuses occurrence_transport_missing_reference_extent_refuses occurrence_transport_order_reversal_changes_nothing occurrence_transport_production_index_categories occurrence_transport_type_mention_admits_declaration occurrence_transport_validates_through_existing_authorities"
run_legs "$H1T" "$PART/target-matrix/release/gunbc" dag/test/claim/occurrence_transport_clause_d_acceptance.dag 3cce3733643f98b8e0aa3f7dbf17b650d44fee4c "$H1T/tmp_cat37_rows.tsv" "$H1T/tmp_cat37" $NAMES
echo DONE > $H1T/tmp_cat37_done

# 2a) b71e same-host additions per manager msg_1388fcfc: host_route (producer_manifest already ran as matrix leg 15)
run_legs "$PART" "$PART/target-matrix/release/gunbc" dag/gunbc/instruments/reference_derived_pool_residency.dag b71e4162085cf55c613ebb80bb0c8f32a1c99efb "$PART/tmp_b71e_add_rows.tsv" "$PART/tmp_b71e_add" host_route
echo DONE > $PART/tmp_b71e_add_done

# 2b) H4 once at 591c6260725 (corrected leg list, crab msg_6bbc0cb1)
run_legs "$AB" "$AB/target/release/gunbc" dag/gunbc/instruments/reference_derived_pool_residency.dag 591c6260725df830c83ff008c6f5a3ef0596054a "$AB/tmp_once_rows.tsv" "$AB/tmp_once" producer_manifest host_route carrier_shape qualification_invocation
echo DONE > $AB/tmp_once_done

# 3) H3 partial: stage tree + fresh driver, then existing legs
if [ ! -d "$H3T" ]; then
  git -C "$MAIN" worktree add --detach "$H3T" cecb889536ae1103a49a13a9e4b1c2a47284287b >> $MAIN/tmp_chain.log 2>&1
  git -C "$MAIN" worktree lock --reason "still-cat-267 H3 A2-partial legs for still-crab-611 msg msg_37a6afb0" "$H3T" >> $MAIN/tmp_chain.log 2>&1
fi
cd "$H3T" || exit 1
env CARGO_TARGET_DIR=$H3T/target-h3 CARGO_BUILD_JOBS=16 RUSTC_WRAPPER= /opt/cargo/bin/cargo build --release -p v1-compiler >> $MAIN/tmp_chain.log 2>&1
run_legs "$H3T" "$H3T/target-h3/release/gunbc" dag/gunbc/instruments/reference_derived_pool_residency.dag cecb889536ae1103a49a13a9e4b1c2a47284287b "$H3T/tmp_a2_rows.tsv" "$H3T/tmp_a2" host_route qualification_invocation carrier_shape
echo DONE > $H3T/tmp_a2_done
