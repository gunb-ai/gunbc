//! A single RRB implementation for already reference-counted, owned records.
//! Erasing the existing handle does not allocate a second box. It does widen
//! the slot and requires a checked downcast when the payload is read.
mod sequence_spine;
#[path = "sequence_spine/vector.rs"]
mod vector;
type Sequence<T> = vector::Sequence<Shared, T>;

use std::any::Any;
use std::rc::Rc;

struct Shared;

impl vector::Layout for Shared {
    type Slot<T: 'static> = Rc<dyn Any>;

    fn pack<T: 'static>(value: Rc<T>) -> Rc<dyn Any> {
        value
    }

    fn borrow<T: 'static>(slot: &Rc<dyn Any>) -> &T {
        slot.downcast_ref().expect("sequence element type")
    }

    fn unpack<T: 'static>(slot: Rc<dyn Any>) -> Rc<T> {
        slot.downcast().expect("sequence element type")
    }
}

#[test]
fn sequence_contract() {
    sequence_spine::exercise();
}
