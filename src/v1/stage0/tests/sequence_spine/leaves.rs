use std::any::Any;
use std::marker::PhantomData;
use std::rc::Rc;

// All siblings have the same height. Each branch has 2..=FANOUT children.
// A leaf holds 1..=CAPACITY handles. Only boundary leaves can be partial
// during construction, and a split can also leave partial interior leaves
// after rejoining. Navigate by subtree lengths rather than a fixed stride.
const FANOUT: usize = 16;
const CAPACITY: usize = 64;

type Page<T> = Vec<Rc<T>>;
type Root = Option<Node>;

#[derive(Clone)]
struct Node {
    len: usize,
    height: usize,
    data: Data,
}

#[derive(Clone)]
enum Data {
    Leaf(Rc<dyn Any>),
    Branch(Rc<Vec<Node>>),
}

impl Node {
    fn branch(children: Vec<Self>) -> Self {
        assert!((2..=FANOUT).contains(&children.len()));
        let height = children[0].height + 1;
        assert!(children.iter().all(|child| child.height + 1 == height));
        Self {
            len: children.iter().map(|child| child.len).sum(),
            height,
            data: Data::Branch(Rc::new(children)),
        }
    }

    fn children(self) -> Vec<Self> {
        let Data::Branch(children) = self.data else {
            unreachable!()
        };
        Rc::unwrap_or_clone(children)
    }

    // Descend only on the taller side. Return one or two siblings to the
    // parent, splitting a full branch before propagating the extra child.
    fn join(left: Self, right: Self) -> Vec<Self> {
        let mut children = match left.height.cmp(&right.height) {
            std::cmp::Ordering::Equal if left.height == 0 => return vec![left, right],
            std::cmp::Ordering::Equal => {
                let mut children = left.children();
                children.extend(right.children());
                children
            }
            std::cmp::Ordering::Greater => {
                let mut children = left.children();
                let last = children.pop().unwrap();
                children.extend(Self::join(last, right));
                children
            }
            std::cmp::Ordering::Less => {
                let mut children = right.children();
                let first = children.remove(0);
                let mut joined = Self::join(left, first);
                joined.extend(children);
                joined
            }
        };
        if children.len() <= FANOUT {
            vec![Self::branch(children)]
        } else {
            let rest = children.split_off(children.len() / 2);
            vec![Self::branch(children), Self::branch(rest)]
        }
    }

    fn root(mut children: Vec<Self>) -> Root {
        match children.len() {
            0 | 1 => children.pop(),
            _ => Some(Self::branch(children)),
        }
    }

    fn concat(left: Root, right: Root) -> Root {
        match (left, right) {
            (Some(a), Some(b)) => Self::root(Self::join(a, b)),
            (a, b) => a.or(b),
        }
    }

    fn locate(children: &[Self], mut index: usize) -> (usize, usize) {
        for (slot, child) in children.iter().enumerate() {
            if index < child.len {
                return (slot, index);
            }
            index -= child.len;
        }
        unreachable!("index checked at the root")
    }

    fn split(self, index: usize, cut: fn(Rc<dyn Any>, usize) -> (Node, Node)) -> (Root, Root) {
        if index == 0 {
            return (None, Some(self));
        }
        if index == self.len {
            return (Some(self), None);
        }
        match self.data {
            Data::Leaf(data) => {
                let (left, right) = cut(data, index);
                (Some(left), Some(right))
            }
            Data::Branch(children) => {
                let mut prefix = Rc::unwrap_or_clone(children);
                let (slot, offset) = Self::locate(&prefix, index);
                let suffix = prefix.split_off(slot + 1);
                let (a, b) = prefix.pop().unwrap().split(offset, cut);
                (
                    Self::concat(Self::root(prefix), a),
                    Self::concat(b, Self::root(suffix)),
                )
            }
        }
    }

    fn leaf(&self, index: usize) -> (&dyn Any, usize) {
        match &self.data {
            Data::Leaf(data) => (data.as_ref(), index),
            Data::Branch(children) => {
                let (slot, offset) = Self::locate(children, index);
                children[slot].leaf(offset)
            }
        }
    }

    fn leaf_mut(&mut self, index: usize) -> (&mut Rc<dyn Any>, usize) {
        match &mut self.data {
            Data::Leaf(data) => (data, index),
            Data::Branch(children) => {
                let (slot, offset) = Self::locate(children, index);
                Rc::make_mut(children)[slot].leaf_mut(offset)
            }
        }
    }
}

// Only this typed boundary constructs leaves. Invariance prevents changing
// the expected page type via subtyping. No unchecked casts or raw pointers.
pub(super) struct Sequence<T: 'static> {
    root: Root,
    tail: Page<T>,
    element: PhantomData<fn(T) -> T>,
}

impl<T> Clone for Sequence<T> {
    fn clone(&self) -> Self {
        Self {
            root: self.root.clone(),
            tail: self.tail.clone(),
            element: PhantomData,
        }
    }
}

impl<T: 'static> Sequence<T> {
    pub(super) fn slot_bytes() -> usize {
        std::mem::size_of::<Rc<T>>()
    }
    pub(super) fn new() -> Self {
        Self {
            root: None,
            tail: Vec::new(),
            element: PhantomData,
        }
    }

    fn page(items: Page<T>) -> Node {
        assert!((1..=CAPACITY).contains(&items.len()));
        Node {
            len: items.len(),
            height: 0,
            data: Data::Leaf(Rc::new(items)),
        }
    }

    fn page_mut(data: &mut Rc<dyn Any>) -> &mut Page<T> {
        if Rc::strong_count(data) != 1 {
            *data = Rc::new(data.downcast_ref::<Page<T>>().unwrap().clone());
        }
        Rc::get_mut(data).unwrap().downcast_mut().unwrap()
    }

    fn prefix_len(&self) -> usize {
        self.root.as_ref().map_or(0, |node| node.len)
    }

    // Keep the growing edge typed. An ordinary push neither traverses
    // branches nor performs a type check on an already known page.
    fn flush(&mut self) {
        if self.tail.is_empty() {
            return;
        }
        let page = std::mem::take(&mut self.tail);
        let node = Self::page(page);
        self.root = Node::concat(self.root.take(), Some(node));
    }

    pub(super) fn push(&mut self, value: Rc<T>) {
        self.tail.push(value);
        if self.tail.len() == CAPACITY {
            self.flush();
        }
    }

    pub(super) fn get(&self, index: usize) -> Option<&T> {
        let prefix = self.prefix_len();
        if index >= prefix {
            return self.tail.get(index - prefix).map(Rc::as_ref);
        }
        let root = self.root.as_ref().unwrap();
        let (leaf, offset) = root.leaf(index);
        Some(leaf.downcast_ref::<Page<T>>().unwrap()[offset].as_ref())
    }

    pub(super) fn replace(&mut self, index: usize, value: Rc<T>) -> Rc<T> {
        let prefix = self.prefix_len();
        if index >= prefix {
            return std::mem::replace(&mut self.tail[index - prefix], value);
        }
        let root = self.root.as_mut().unwrap();
        let (leaf, offset) = root.leaf_mut(index);
        std::mem::replace(&mut Self::page_mut(leaf)[offset], value)
    }

    pub(super) fn split(&mut self, index: usize) -> Self {
        let prefix = self.prefix_len();
        assert!(index <= prefix + self.tail.len());
        if index >= prefix {
            let rest = self.tail.split_off(index - prefix);
            return Self {
                root: None,
                tail: rest,
                element: PhantomData,
            };
        }
        let root = self.root.take().expect("split inside the prefix");
        let (left, right) = root.split(index, |data, offset| {
            let mut page = Rc::unwrap_or_clone(data.downcast::<Page<T>>().unwrap());
            let rest = page.split_off(offset);
            (Self::page(page), Self::page(rest))
        });
        self.root = left;
        Self {
            root: right,
            tail: std::mem::take(&mut self.tail),
            element: PhantomData,
        }
    }

    pub(super) fn append(&mut self, right: Self) {
        if right.root.is_none() {
            for item in right.tail {
                self.push(item);
            }
            return;
        }
        self.flush();
        self.root = Node::concat(self.root.take(), right.root);
        self.tail = right.tail;
    }

    pub(super) fn iter(&self) -> impl Iterator<Item = &T> {
        let mut pending: Vec<_> = self.root.iter().collect();
        std::iter::from_fn(move || loop {
            match &pending.pop()?.data {
                Data::Leaf(data) => return Some(data.downcast_ref::<Page<T>>().unwrap().iter()),
                Data::Branch(children) => pending.extend(children.iter().rev()),
            }
        })
        .flatten()
        .chain(self.tail.iter())
        .map(Rc::as_ref)
    }

    pub(super) fn into_values(self) -> impl Iterator<Item = Rc<T>> {
        let mut pending: Vec<_> = self.root.into_iter().collect();
        std::iter::from_fn(move || loop {
            match pending.pop()?.data {
                Data::Leaf(data) => {
                    return Some(Rc::unwrap_or_clone(data.downcast::<Page<T>>().unwrap()))
                }
                Data::Branch(children) => {
                    pending.extend(Rc::unwrap_or_clone(children).into_iter().rev())
                }
            }
        })
        .flatten()
        .chain(self.tail)
    }
}
