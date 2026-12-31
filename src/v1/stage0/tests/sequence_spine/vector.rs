use im::Vector;
use std::marker::PhantomData;
use std::rc::Rc;
pub(super) trait Layout {
    type Slot<T: 'static>: Clone;
    fn pack<T: 'static>(value: Rc<T>) -> Self::Slot<T>;
    fn borrow<T: 'static>(slot: &Self::Slot<T>) -> &T;
    fn unpack<T: 'static>(slot: Self::Slot<T>) -> Rc<T>;
}

// The backing vector never crosses this boundary. Invariance prevents a
// subtype coercion from changing the concrete type expected on readback.
pub(super) struct Sequence<L: Layout, T: 'static> {
    slots: Vector<L::Slot<T>>,
    element: PhantomData<fn(T) -> T>,
}

impl<L: Layout, T: 'static> Clone for Sequence<L, T> {
    fn clone(&self) -> Self {
        Self {
            slots: self.slots.clone(),
            element: PhantomData,
        }
    }
}

impl<L: Layout, T: 'static> Sequence<L, T> {
    pub(super) fn slot_bytes() -> usize {
        std::mem::size_of::<L::Slot<T>>()
    }
    pub(super) fn new() -> Self {
        Self {
            slots: Vector::new(),
            element: PhantomData,
        }
    }

    pub(super) fn push(&mut self, value: Rc<T>) {
        self.slots.push_back(L::pack(value));
    }

    pub(super) fn get(&self, index: usize) -> Option<&T> {
        self.slots.get(index).map(L::borrow::<T>)
    }

    pub(super) fn replace(&mut self, index: usize, value: Rc<T>) -> Rc<T> {
        L::unpack::<T>(self.slots.set(index, L::pack(value)))
    }

    pub(super) fn split(&mut self, index: usize) -> Self {
        Self {
            slots: self.slots.split_off(index),
            element: PhantomData,
        }
    }

    pub(super) fn append(&mut self, right: Self) {
        self.slots.append(right.slots);
    }

    pub(super) fn iter(&self) -> impl DoubleEndedIterator<Item = &T> {
        self.slots.iter().map(L::borrow::<T>)
    }

    pub(super) fn into_values(self) -> impl Iterator<Item = Rc<T>> {
        self.slots.into_iter().map(L::unpack::<T>)
    }
}
