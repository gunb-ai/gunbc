use super::*;
use crate::v1_std_core::ErrorNode;
use std::rc::Rc;

/// True when this diagnostic is an exact named row above — same file AND same unresolved
/// type. Any other diagnostic, including a different unresolved type in the same file,
/// is not exempt.
pub(crate) fn class_b_diagnostic_is_named_exception(d: &Rc<ErrorNode>) -> bool {
    use crate::v1_std_core::CompilerDiagnostic;
    let CompilerDiagnostic::UnresolvedType { name, span } = d.diagnostic.as_ref() else {
        return false;
    };
    CLASS_B_ACCIDENTAL_COVERAGE_EXCEPTIONS
        .iter()
        .any(|(file, ty)| span.file == *file && name == ty)
}
