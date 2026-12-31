// Closed string fields in a transport declaration can be inspected without executing the module.
use super::{
    default_source_roots, extdeps_record_field_value, keyed_module_lookup::keyed_module_path,
    parse_extdeps_module_items, ExtdepsParsedModule,
};
use crate::v1_std_core::{
    expr_literal_string_optional, expr_var_name_at, field_access_base, field_access_field_at,
    import_is_all, import_specific_names_at, ExprData, Node, ParsedModuleItemKind, StringPart,
};
use std::collections::HashSet;
use std::rc::Rc;

fn local_data(module: &ExtdepsParsedModule, name: &str) -> Option<Rc<Node>> {
    let mut found = module.tree.children.iter().filter(|item| {
        item.module_item_kind == ParsedModuleItemKind::ModuleItemDataValue && item.name == name
    });
    let item = found.next()?;
    found.next().is_none().then(|| item.clone())
}

fn named_data(
    module: &ExtdepsParsedModule,
    name: &str,
    source_roots: &[String],
) -> Option<(ExtdepsParsedModule, Rc<Node>)> {
    if let Some(item) = local_data(module, name) {
        return Some((module.clone(), item));
    }
    let mut resolved = None;
    for import in module.tree.params.iter() {
        if !import_specific_names_at(import.clone(), module.indices.clone())
            .iter()
            .any(|n| n == name)
            && !import_is_all(import.clone())
        {
            continue;
        }
        let path = keyed_module_path(source_roots, &import.name)?;
        let owner = parse_extdeps_module_items(&path);
        if let Some(item) = local_data(&owner, name) {
            if resolved.is_some() {
                return None;
            }
            resolved = Some((owner, item));
        }
    }
    resolved
}

fn constant_text(
    module: &ExtdepsParsedModule,
    expr: &Rc<Node>,
    source_roots: &[String],
    active: &mut HashSet<(String, String)>,
) -> Option<String> {
    crate::v1_interpreter::value_depth_guarded(|| match expr.expr_data.as_ref() {
        ExprData::ExprLiteral { .. } => expr_literal_string_optional(expr.clone()),
        ExprData::ExprVar { .. } | ExprData::ExprFieldAccess { .. } => {
            let (base, field) = match expr.expr_data.as_ref() {
                ExprData::ExprFieldAccess { .. } => (
                    field_access_base(expr.clone()),
                    Some(field_access_field_at(expr.clone(), module.indices.clone())),
                ),
                _ => (expr.clone(), None),
            };
            if !matches!(base.expr_data.as_ref(), ExprData::ExprVar { .. }) {
                return None;
            }
            let name = expr_var_name_at(base, module.indices.clone());
            let (owner, item) = named_data(module, &name, source_roots)?;
            let key = (
                owner.tree.name.clone(),
                match field.as_ref() {
                    Some(f) => format!("{name}.{f}"),
                    None => name,
                },
            );
            if !active.insert(key.clone()) {
                return None;
            }
            let body = item.body.as_ref()?;
            let value = match field {
                Some(f) => extdeps_record_field_value(body, &f, &owner.indices)?,
                None => body.clone(),
            };
            let result = constant_text(&owner, &value, source_roots, active);
            active.remove(&key);
            result
        }
        ExprData::ExprStringInterp => {
            let mut text = String::new();
            for part in
                crate::v1_compiler_emit_core_support::extract_string_interp_parts(expr.clone())
                    .iter()
            {
                match part.as_ref() {
                    StringPart::Text { value } => text.push_str(value),
                    StringPart::Interpolation { expr } => {
                        text.push_str(&constant_text(module, expr, source_roots, active)?)
                    }
                }
            }
            Some(text)
        }
        _ => None,
    })
}

/// Project immutable string data or one of its record fields. Operation inputs shadow declarations.
/// The executable-position rule remains in the caller. Calls, host reads and dynamic fields
/// have no static projection.
pub(super) fn word(
    module: &ExtdepsParsedModule,
    expr: &Rc<Node>,
    is_input: impl Fn(&str) -> bool,
) -> Option<String> {
    let base = match expr.expr_data.as_ref() {
        ExprData::ExprVar { .. } => expr.clone(),
        ExprData::ExprFieldAccess { .. } => field_access_base(expr.clone()),
        _ => return None,
    };
    if !matches!(base.expr_data.as_ref(), ExprData::ExprVar { .. }) {
        return None;
    }
    let name = expr_var_name_at(base, module.indices.clone());
    if is_input(&name) {
        return None;
    }
    constant_text(module, expr, &default_source_roots(), &mut HashSet::new())
}
