//! Check the identity selected for each representative spelling, including
//! both names of a delegated map operation.
use v1_compiler::v1_interpreter_dispatch_generated::{
    lookup_eval_algebra_method_inner, lookup_eval_builtin_inner,
    lookup_eval_call_bridge_std_host_text, lookup_eval_call_bridge_std_machine_word,
    lookup_eval_call_bridge_std_node, lookup_eval_call_native_intercept,
    lookup_try_v2_std_collection_map_primitive_grounding, EvalAlgebraMethodArm::*,
    EvalBuiltinArm::*, EvalCallBridgeStdHostTextArm::*, EvalCallBridgeStdMachineWordArm::*,
    EvalCallBridgeStdNodeArm::*, EvalCallNativeInterceptArm::*,
    TryV2StdCollectionMapPrimitiveGroundingArm::*,
};

#[test]
fn generated_lookup_covers_representative_spellings_per_site() {
    for (name, arm) in [
        ("to_string", FreeCallToString),
        ("map_insert", FreeCallMapInsert),
        ("get", FreeCallGet),
        ("observed_monotonic_nanos", FreeCallObservedMonotonicNanos),
    ] {
        assert_eq!(lookup_eval_builtin_inner(name), Some(arm), "{name}");
    }
    for (name, arm) in [
        ("lookup", MethodCallLookup),
        ("map", MethodCallMap),
        ("length", MethodCallLength),
        ("fold", MethodCallFold),
    ] {
        assert_eq!(lookup_eval_algebra_method_inner(name), Some(arm), "{name}");
    }
    for (name, arm) in [
        ("map_insert", MapGroundingMapInsert),
        ("map_insert_primitive_delegate", MapGroundingMapInsert),
        ("map_lookup", MapGroundingLookup),
        ("map_lookup_primitive_delegate", MapGroundingLookup),
    ] {
        assert_eq!(
            lookup_try_v2_std_collection_map_primitive_grounding(name),
            Some(arm),
            "{name}"
        );
    }
    assert_eq!(
        lookup_eval_call_bridge_std_node("symbol_lexeme"),
        Some(V4BridgeSymbolLexeme)
    );
    assert_eq!(
        lookup_eval_call_bridge_std_host_text("chars"),
        Some(V4BridgeHostTextChars)
    );
    assert_eq!(
        lookup_eval_call_bridge_std_machine_word("machine_word_native_operate"),
        Some(V4BridgeMachineWordNativeOperate)
    );
    assert_eq!(
        lookup_eval_call_native_intercept("fold_list"),
        Some(NativeInterceptFoldList)
    );
}

#[test]
fn generated_enums_are_copy_and_distinct() {
    fn distinct<T: Copy + Eq + std::fmt::Debug>(a: T, b: T) {
        assert_ne!(a, b);
    }
    distinct(FreeCallToString, FreeCallMapInsert);
    distinct(MethodCallLookup, MethodCallMap);
    distinct(V4BridgeSymbolInternLexeme, V4BridgeSymbolLexeme);
    distinct(MapGroundingMapInsert, MapGroundingEmptyMap);
    distinct(NativeInterceptFoldList, NativeInterceptFoldListRight);
}
