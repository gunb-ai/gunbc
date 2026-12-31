//! Share branching and navigation while keeping a typed array per leaf.
//! This is an isolated candidate. No seed value crosses this test boundary.
#[path = "sequence_spine/leaves.rs"]
mod leaves;
mod sequence_spine;
use leaves::Sequence;

#[test]
fn sequence_contract() {
    sequence_spine::exercise();
}
