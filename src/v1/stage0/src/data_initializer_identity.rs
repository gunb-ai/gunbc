//! Map an authored type declaration back to its module in the interpreter.
use std::rc::Rc;

use im::HashMap;

use crate::v1_compiler_infer_items::{item_kind, ItemKind, TypedModule};
use crate::v1_interpreter::InterpContext;
use crate::v1_std_core::{authored_name_at, NewlineIndex, Node};

type SourceIndices = Rc<HashMap<String, Rc<NewlineIndex>>>;

pub(crate) fn module_path_for_type_decl_node(
    ctx: &InterpContext,
    type_item: &Rc<Node>,
    si: &SourceIndices,
) -> Option<String> {
    let key = (
        type_item.span.file.to_string(),
        authored_name_at(si.clone(), type_item.clone()),
    );
    ctx.type_decl_index()
        .module_by_file_and_type_name
        .get(&key)
        .cloned()
}

/// Built lazily from the interpreter's modules. Preserve the first declaration
/// when the same file and type name appear more than once.
pub struct TypeDeclIndex {
    module_by_file_and_type_name: std::collections::HashMap<(String, String), String>,
}

pub fn build_type_decl_index(
    modules: &im::Vector<Rc<TypedModule>>,
    si: &SourceIndices,
) -> TypeDeclIndex {
    let mut module_by_file_and_type_name = std::collections::HashMap::new();
    for tm in modules.iter() {
        let mod_name = authored_name_at(si.clone(), tm.module.clone());
        for item in tm.items.iter() {
            if item_kind(Rc::clone(item)) == ItemKind::TypeItem {
                let authored = authored_name_at(si.clone(), Rc::clone(item));
                module_by_file_and_type_name
                    .entry((item.span.file.to_string(), authored))
                    .or_insert_with(|| mod_name.clone());
            }
        }
    }
    TypeDeclIndex {
        module_by_file_and_type_name,
    }
}
