#!/usr/bin/env bash
# T2 leg: run the piece's native controls in the merged tree and read the acquisition counters the
# double-count question depends on. No claim dispatch here (that is T3); at most one heal round here.
# RUN AS (queued form; the wall is OUTSIDE the launcher, heavy-fifo holds the slot):
#   heavy-fifo.sh bold-dove-139 T2_controls /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- \
#     bash <lane>/turn_launcher.sh <lane>/t2_controls.sh <lane>/t2_turn.log
# START IT DETACHED FROM THE TOOL CALL, then poll the log: a tool-call cap that kills the wall leaves nothing
# to sweep. If the wall is killed anyway, sweep by the mark= on its first log line and report it.
set -uo pipefail
WT=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
# The launcher exports the private CARGO_TARGET_DIR for the whole turn; this body never changes it. It must be
# the checkout's own target/ because heal spawns the RELATIVE target/release/gunbc (gunbc.gunbc_cli_command::
# gunbc_program), so a binary elsewhere is invisible to heal and a stale one there repairs the tree back to its
# own old emitter (gunbc.recurring_failure_mode::a_required_regen_round_repairs_the_tree_back_to_its_own_stale_emitter).
if [ "${CARGO_TARGET_DIR:-}" != "$WT/target" ]; then
  echo "t2: REFUSING, CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-<unset>} is not $WT/target" >&2; exit 43
fi
if [ -n "${RUSTC_WRAPPER:-}" ]; then echo "t2: REFUSING, RUSTC_WRAPPER is set" >&2; exit 43; fi
source "$LANE/toolchain_guard.sh"
clean_tree_gate "$WT" || exit 42
# DRY runs nothing, so it needs no heavy slot; a real run still refuses outside one.
if ! fifo_slot_guard bold-dove-139 T2_controls; then [ "${DRY:-0}" = "1" ] || exit 41; fi
toolchain_guard "$WT" || exit 43
echo "T2 start=$(date -u +%FT%TZ) head=$(git rev-parse HEAD) tree=$(git rev-parse 'HEAD^{tree}') dirty=$(git status --porcelain | wc -l) target=$CARGO_TARGET_DIR"
# Names below are the POST-MERGE spellings this PR will carry (renamed per the ownership ruling). The list is
# re-derived from the merged tree before the leg runs; a filter that matches no test is a FAILURE, not a pass.
FILTERS=(
  successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot
  the_same_governed_root_supplied_twice_acquires_the_provider_once
  one_provider_acquired_once_through
  a_governed_corpus_reached_through_a_symlink_alone_acquires_the_provider_once
  a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once
  a_governed_corpus_reached_through_a_symlink_second_acquires_the_provider_once
  a_governed_corpus_spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once
  a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once
  a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once
  a_custom_corpus_behind_a_symlink_root_named_second_acquires_the_physical_provider_once
  a_derived_roster_directory_acquires_every_physical_row_once
  a_regular_file_that_cannot_be_read_still_stays_in_the_receipt
  a_file_fact_recorded_without_the_bytes_consumed_is_refused
  a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk
  pa::the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider
)
fails=0
# An entry prefixed `pa::` lives in cli_run/provider_acquire.rs, not demand_acquire.rs; running it under the
# demand_acquire module would match zero tests, and a zero-test filter must fail this leg rather than pass quietly.
for entry in "${FILTERS[@]}"; do
  case "$entry" in
    pa::*) mod="cli_run::provider_acquire::tests"; f="${entry#pa::}" ;;
    *)     mod="cli_run::demand_acquire::tests";  f="$entry" ;;
  esac
  echo "=== filter: $mod::$f"
  if [ "${DRY:-0}" = "1" ]; then
    echo "DRY: (cd $WT && timeout 900 cargo test --release -p v1-compiler --lib -- \"$mod::$f\" --exact)"
    continue
  fi
  # one run per filter; the log lives in the lane, never inside the checkout
  timeout 900 cargo test --release -p v1-compiler --lib -- "$mod::$f" --exact > "$LANE/t2_$f.log" 2>&1
  rc=$?
  tail -14 "$LANE/t2_$f.log"
  out=$(grep -E "^test result:" "$LANE/t2_$f.log" | head -1)
  ran=$(printf '%s' "$out" | sed -n 's/.*test result: [a-z]*\. \([0-9]*\) passed.*/\1/p')
  echo "filter $f: rc=$rc result_line=[$out] passed_count=${ran:-?}"
  if [ "${ran:-0}" -lt 1 ]; then echo "filter $f: NO TEST RAN -- the name is wrong or the control is gone"; fails=$((fails+1)); fi
  if [ "$rc" -ne 0 ]; then fails=$((fails+1)); fi
done
echo "T2 end=$(date -u +%FT%TZ) filters=${#FILTERS[@]} problems=$fails"
[ "$fails" -eq 0 ] || exit 44
