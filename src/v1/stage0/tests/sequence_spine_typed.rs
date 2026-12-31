//! Control for sequence_spine_shared. Keep the two binaries separate so that
//! each includes only the tree specializations required by its own layout.
mod sequence_spine;
#[path = "sequence_spine/vector.rs"]
mod vector;
type Sequence<T> = vector::Sequence<Typed, T>;

use std::rc::Rc;

struct Typed;

impl vector::Layout for Typed {
    type Slot<T: 'static> = Rc<T>;

    fn pack<T: 'static>(value: Rc<T>) -> Rc<T> {
        value
    }

    fn borrow<T: 'static>(slot: &Rc<T>) -> &T {
        slot
    }

    fn unpack<T: 'static>(slot: Rc<T>) -> Rc<T> {
        slot
    }
}

#[test]
fn sequence_contract() {
    sequence_spine::exercise();
}
