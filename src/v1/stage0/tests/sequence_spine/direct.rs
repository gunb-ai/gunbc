// Include the projected modules in the same paths as the ordinary seed.
// All unrelated declaration types come from the linked production library.
use v1_compiler::{
    extdeps_languages_dag_syntax, std_import_statement, std_occurrence_identity,
    std_primitive_projection, std_source_annotation, std_syntax, std_target_representation,
    std_types, v1_compiler_languages, NonEmptyBTreeSet, NonEmptyVec,
};

// The same list-push call sites keep the normal runtime for character
// codes, annotations and syntax nodes. Only token storage changes.
mod v1_rt {
    use super::{LeafTokens, Rc, Token};
    pub use v1_compiler::v1_rt::*;

    pub trait Push<T> {
        fn push_item(self: Rc<Self>, item: T) -> Rc<Self>;
    }

    impl<T: Clone> Push<T> for im::Vector<T> {
        fn push_item(self: Rc<Self>, item: T) -> Rc<Self> {
            v1_compiler::v1_rt::rc_list_push(self, item)
        }
    }

    impl Push<Rc<Token>> for LeafTokens {
        fn push_item(mut self: Rc<Self>, item: Rc<Token>) -> Rc<Self> {
            Rc::make_mut(&mut self).0.push(item);
            self
        }
    }

    pub fn rc_list_push<T, S: Push<T>>(items: Rc<S>, item: T) -> Rc<S> {
        items.push_item(item)
    }
}

mod v1_std_core {
    use std::rc::Rc;
    pub use v1_compiler::v1_std_core::*;
    include!(concat!(env!("OUT_DIR"), "/leaf_core.rs"));
}

#[allow(
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    unused_braces, // quote emits the generated nested blocks on a single line.
    dead_code,
    non_shorthand_field_patterns,
    suspicious_double_ref_op,
    clippy::all
)]
mod v1_compiler_parse {
    include!(concat!(env!("OUT_DIR"), "/leaf_parser.rs"));
}

#[allow(
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    unused_braces,
    dead_code,
    non_shorthand_field_patterns,
    suspicious_double_ref_op,
    clippy::all
)]
mod v1_compiler_tokenize {
    include!(concat!(env!("OUT_DIR"), "/leaf_lexer.rs"));
}

#[derive(Clone)]
pub(crate) struct LeafTokens(Sequence<Token>);

impl Default for LeafTokens {
    fn default() -> Self {
        Self(Sequence::new())
    }
}

impl LeafTokens {
    fn get(&self, index: usize) -> Option<&Rc<Token>> {
        self.0.handle(index)
    }

    fn iter(&self) -> impl Iterator<Item = &Rc<Token>> {
        self.0.handles()
    }
}

impl PartialEq for LeafTokens {
    fn eq(&self, other: &Self) -> bool {
        self.iter().eq(other.iter())
    }
}

impl std::fmt::Debug for LeafTokens {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl serde::Serialize for LeafTokens {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.iter())
    }
}

impl<'de> serde::Deserialize<'de> for LeafTokens {
    fn deserialize<D: serde::Deserializer<'de>>(decoder: D) -> Result<Self, D::Error> {
        let mut sequence = Sequence::new();
        for token in <Vec<Rc<Token>> as serde::Deserialize>::deserialize(decoder)? {
            sequence.push(token);
        }
        Ok(Self(sequence))
    }
}
