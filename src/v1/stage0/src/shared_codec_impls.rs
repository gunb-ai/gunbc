//! PROBE: SharedCodec impls for the ResolvedGraph closure (throwaway).
use crate::shared_codec::{SharedCodec, Encoder, Decoder, DecodeError};

// SHARED-CODEC PROBE impl for std_algebra::AlgebraFieldTemplate
impl SharedCodec for crate::std_algebra::AlgebraFieldTemplate {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.param_types.encode(enc);
        self.return_type.encode(enc);
        self.size_effect.encode(enc);
        self.cost_shape.encode(enc);
        self.callback_element_position.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_algebra::AlgebraFieldTemplate { name: SharedCodec::decode(dec)?, param_types: SharedCodec::decode(dec)?, return_type: SharedCodec::decode(dec)?, size_effect: SharedCodec::decode(dec)?, cost_shape: SharedCodec::decode(dec)?, callback_element_position: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_algebra::AlgebraTypeTemplate
impl SharedCodec for crate::std_algebra::AlgebraTypeTemplate {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_algebra::AlgebraTypeTemplate::ReceiverSelf => { enc.byte(0); }
            crate::std_algebra::AlgebraTypeTemplate::ReceiverElement => { enc.byte(1); }
            crate::std_algebra::AlgebraTypeTemplate::ReceiverElementOrSelf => { enc.byte(2); }
            crate::std_algebra::AlgebraTypeTemplate::ReceiverKey => { enc.byte(3); }
            crate::std_algebra::AlgebraTypeTemplate::ReceiverValue => { enc.byte(4); }
            crate::std_algebra::AlgebraTypeTemplate::NamedTemplate { name } => { enc.byte(5); name.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::ContainerOf { source, element } => { enc.byte(6); source.encode(enc); element.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::OptionalOf { inner } => { enc.byte(7); inner.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::WitnessOf { inner } => { enc.byte(8); inner.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::TupleOf { first, second } => { enc.byte(9); first.encode(enc); second.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::CallableOf { params, return_type } => { enc.byte(10); params.encode(enc); return_type.encode(enc); }
            crate::std_algebra::AlgebraTypeTemplate::AlgebraTypeVariable { id } => { enc.byte(11); id.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(12, "AlgebraTypeTemplate")? {
            0 => Ok(crate::std_algebra::AlgebraTypeTemplate::ReceiverSelf),
            1 => Ok(crate::std_algebra::AlgebraTypeTemplate::ReceiverElement),
            2 => Ok(crate::std_algebra::AlgebraTypeTemplate::ReceiverElementOrSelf),
            3 => Ok(crate::std_algebra::AlgebraTypeTemplate::ReceiverKey),
            4 => Ok(crate::std_algebra::AlgebraTypeTemplate::ReceiverValue),
            5 => Ok(crate::std_algebra::AlgebraTypeTemplate::NamedTemplate { name: SharedCodec::decode(dec)? }),
            6 => Ok(crate::std_algebra::AlgebraTypeTemplate::ContainerOf { source: SharedCodec::decode(dec)?, element: SharedCodec::decode(dec)? }),
            7 => Ok(crate::std_algebra::AlgebraTypeTemplate::OptionalOf { inner: SharedCodec::decode(dec)? }),
            8 => Ok(crate::std_algebra::AlgebraTypeTemplate::WitnessOf { inner: SharedCodec::decode(dec)? }),
            9 => Ok(crate::std_algebra::AlgebraTypeTemplate::TupleOf { first: SharedCodec::decode(dec)?, second: SharedCodec::decode(dec)? }),
            10 => Ok(crate::std_algebra::AlgebraTypeTemplate::CallableOf { params: SharedCodec::decode(dec)?, return_type: SharedCodec::decode(dec)? }),
            11 => Ok(crate::std_algebra::AlgebraTypeTemplate::AlgebraTypeVariable { id: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "AlgebraTypeTemplate" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_algebra::CollectionSizeEffect
impl SharedCodec for crate::std_algebra::CollectionSizeEffect {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_algebra::CollectionSizeEffect::ShrinkEffect => { enc.byte(0); }
            crate::std_algebra::CollectionSizeEffect::ProjectionEffect => { enc.byte(1); }
            crate::std_algebra::CollectionSizeEffect::IdentityEffect => { enc.byte(2); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "CollectionSizeEffect")? {
            0 => Ok(crate::std_algebra::CollectionSizeEffect::ShrinkEffect),
            1 => Ok(crate::std_algebra::CollectionSizeEffect::ProjectionEffect),
            2 => Ok(crate::std_algebra::CollectionSizeEffect::IdentityEffect),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "CollectionSizeEffect" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_algebra::ContainerSource
impl SharedCodec for crate::std_algebra::ContainerSource {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_algebra::ContainerSource::SameAsReceiver => { enc.byte(0); }
            crate::std_algebra::ContainerSource::Named { name } => { enc.byte(1); name.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "ContainerSource")? {
            0 => Ok(crate::std_algebra::ContainerSource::SameAsReceiver),
            1 => Ok(crate::std_algebra::ContainerSource::Named { name: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ContainerSource" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_algebra::CostShape
impl SharedCodec for crate::std_algebra::CostShape {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_algebra::CostShape::ShapeConstant => { enc.byte(0); }
            crate::std_algebra::CostShape::ShapeLinearScan => { enc.byte(1); }
            crate::std_algebra::CostShape::ShapeIterateBody => { enc.byte(2); }
            crate::std_algebra::CostShape::ShapeSortBody => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "CostShape")? {
            0 => Ok(crate::std_algebra::CostShape::ShapeConstant),
            1 => Ok(crate::std_algebra::CostShape::ShapeLinearScan),
            2 => Ok(crate::std_algebra::CostShape::ShapeIterateBody),
            3 => Ok(crate::std_algebra::CostShape::ShapeSortBody),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "CostShape" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_coercion::TypeDeclarationProvenance
impl SharedCodec for crate::std_coercion::TypeDeclarationProvenance {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_coercion::TypeDeclarationProvenance::CorpusDeclared { decl_file } => { enc.byte(0); decl_file.encode(enc); }
            crate::std_coercion::TypeDeclarationProvenance::KernelMinted { minted_name } => { enc.byte(1); minted_name.encode(enc); }
            crate::std_coercion::TypeDeclarationProvenance::DeclarationIdentityAbsent => { enc.byte(2); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "TypeDeclarationProvenance")? {
            0 => Ok(crate::std_coercion::TypeDeclarationProvenance::CorpusDeclared { decl_file: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_coercion::TypeDeclarationProvenance::KernelMinted { minted_name: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_coercion::TypeDeclarationProvenance::DeclarationIdentityAbsent),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "TypeDeclarationProvenance" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_computation::ShrinkFactor
impl SharedCodec for crate::std_computation::ShrinkFactor {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_computation::ShrinkFactor::UnitShrink => { enc.byte(0); }
            crate::std_computation::ShrinkFactor::ConstantShrink { steps } => { enc.byte(1); steps.encode(enc); }
            crate::std_computation::ShrinkFactor::ProportionalShrink { divisor } => { enc.byte(2); divisor.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "ShrinkFactor")? {
            0 => Ok(crate::std_computation::ShrinkFactor::UnitShrink),
            1 => Ok(crate::std_computation::ShrinkFactor::ConstantShrink { steps: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_computation::ShrinkFactor::ProportionalShrink { divisor: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ShrinkFactor" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_content_hash::Fnv1a64Structural
impl SharedCodec for crate::std_content_hash::Fnv1a64Structural {
    fn encode(&self, enc: &mut Encoder) {
        self.digest.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_content_hash::Fnv1a64Structural { digest: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_decl_ref::DeclField
impl SharedCodec for crate::std_decl_ref::DeclField {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_decl_ref::DeclField::WholeDeclaration => { enc.byte(0); }
            crate::std_decl_ref::DeclField::NamedField { field_name } => { enc.byte(1); field_name.encode(enc); }
            crate::std_decl_ref::DeclField::TypeParameter { name } => { enc.byte(2); name.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "DeclField")? {
            0 => Ok(crate::std_decl_ref::DeclField::WholeDeclaration),
            1 => Ok(crate::std_decl_ref::DeclField::NamedField { field_name: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_decl_ref::DeclField::TypeParameter { name: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "DeclField" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_decl_ref::DeclarationRef
impl SharedCodec for crate::std_decl_ref::DeclarationRef {
    fn encode(&self, enc: &mut Encoder) {
        self.module_path.encode(enc);
        self.decl_name.encode(enc);
        self.field.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_decl_ref::DeclarationRef { module_path: SharedCodec::decode(dec)?, decl_name: SharedCodec::decode(dec)?, field: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_generated_provider::GeneratedProviderUnavailableCause
impl SharedCodec for crate::std_generated_provider::GeneratedProviderUnavailableCause {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleAbsent => { enc.byte(0); }
            crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleUnreadable => { enc.byte(1); }
            crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleAmbiguous => { enc.byte(2); }
            crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableDeclarationAbsent => { enc.byte(3); }
            crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableDeclarationRefused => { enc.byte(4); }
            crate::std_generated_provider::GeneratedProviderUnavailableCause::AcquisitionMadeNoProgress => { enc.byte(5); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(6, "GeneratedProviderUnavailableCause")? {
            0 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleAbsent),
            1 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleUnreadable),
            2 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableModuleAmbiguous),
            3 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableDeclarationAbsent),
            4 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::UnavailableDeclarationRefused),
            5 => Ok(crate::std_generated_provider::GeneratedProviderUnavailableCause::AcquisitionMadeNoProgress),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "GeneratedProviderUnavailableCause" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_induction::InductiveField
impl SharedCodec for crate::std_induction::InductiveField {
    fn encode(&self, enc: &mut Encoder) {
        self.type_name.encode(enc);
        self.variant_name.encode(enc);
        self.field_name.encode(enc);
        self.shape.encode(enc);
        self.element_type.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_induction::InductiveField { type_name: SharedCodec::decode(dec)?, variant_name: SharedCodec::decode(dec)?, field_name: SharedCodec::decode(dec)?, shape: SharedCodec::decode(dec)?, element_type: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_induction::RecursionShape
impl SharedCodec for crate::std_induction::RecursionShape {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_induction::RecursionShape::DirectRecursion => { enc.byte(0); }
            crate::std_induction::RecursionShape::ListRecursion => { enc.byte(1); }
            crate::std_induction::RecursionShape::OptionalRecursion => { enc.byte(2); }
            crate::std_induction::RecursionShape::SetRecursion => { enc.byte(3); }
            crate::std_induction::RecursionShape::MapValueRecursion => { enc.byte(4); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(5, "RecursionShape")? {
            0 => Ok(crate::std_induction::RecursionShape::DirectRecursion),
            1 => Ok(crate::std_induction::RecursionShape::ListRecursion),
            2 => Ok(crate::std_induction::RecursionShape::OptionalRecursion),
            3 => Ok(crate::std_induction::RecursionShape::SetRecursion),
            4 => Ok(crate::std_induction::RecursionShape::MapValueRecursion),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "RecursionShape" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_induction::SubValueRelation
impl SharedCodec for crate::std_induction::SubValueRelation {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_induction::SubValueRelation::StrictSubValue { field, factor } => { enc.byte(0); field.encode(enc); factor.encode(enc); }
            crate::std_induction::SubValueRelation::IteratedSubValue { field } => { enc.byte(1); field.encode(enc); }
            crate::std_induction::SubValueRelation::ArithmeticDescent { param, factor } => { enc.byte(2); param.encode(enc); factor.encode(enc); }
            crate::std_induction::SubValueRelation::PreservedValue => { enc.byte(3); }
            crate::std_induction::SubValueRelation::NonIncreasingValue => { enc.byte(4); }
            crate::std_induction::SubValueRelation::StrictAxisErased => { enc.byte(5); }
            crate::std_induction::SubValueRelation::MixedTop => { enc.byte(6); }
            crate::std_induction::SubValueRelation::SubValueUnknown => { enc.byte(7); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(8, "SubValueRelation")? {
            0 => Ok(crate::std_induction::SubValueRelation::StrictSubValue { field: SharedCodec::decode(dec)?, factor: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_induction::SubValueRelation::IteratedSubValue { field: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_induction::SubValueRelation::ArithmeticDescent { param: SharedCodec::decode(dec)?, factor: SharedCodec::decode(dec)? }),
            3 => Ok(crate::std_induction::SubValueRelation::PreservedValue),
            4 => Ok(crate::std_induction::SubValueRelation::NonIncreasingValue),
            5 => Ok(crate::std_induction::SubValueRelation::StrictAxisErased),
            6 => Ok(crate::std_induction::SubValueRelation::MixedTop),
            7 => Ok(crate::std_induction::SubValueRelation::SubValueUnknown),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "SubValueRelation" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_interface_summary::ExportEntry
impl SharedCodec for crate::std_interface_summary::ExportEntry {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.kind.encode(enc);
        self.contract.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_interface_summary::ExportEntry { name: SharedCodec::decode(dec)?, kind: SharedCodec::decode(dec)?, contract: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_interface_summary::ExportKind
impl SharedCodec for crate::std_interface_summary::ExportKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_interface_summary::ExportKind::ExportFn => { enc.byte(0); }
            crate::std_interface_summary::ExportKind::ExportType => { enc.byte(1); }
            crate::std_interface_summary::ExportKind::ExportData => { enc.byte(2); }
            crate::std_interface_summary::ExportKind::ExportService => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "ExportKind")? {
            0 => Ok(crate::std_interface_summary::ExportKind::ExportFn),
            1 => Ok(crate::std_interface_summary::ExportKind::ExportType),
            2 => Ok(crate::std_interface_summary::ExportKind::ExportData),
            3 => Ok(crate::std_interface_summary::ExportKind::ExportService),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ExportKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_interface_summary::InterfaceContract
impl SharedCodec for crate::std_interface_summary::InterfaceContract {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_interface_summary::InterfaceContract::ContractAbsent => { enc.byte(0); }
            crate::std_interface_summary::InterfaceContract::SignatureContract { signature } => { enc.byte(1); signature.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "InterfaceContract")? {
            0 => Ok(crate::std_interface_summary::InterfaceContract::ContractAbsent),
            1 => Ok(crate::std_interface_summary::InterfaceContract::SignatureContract { signature: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "InterfaceContract" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_interface_summary::InterfaceSummary
impl SharedCodec for crate::std_interface_summary::InterfaceSummary {
    fn encode(&self, enc: &mut Encoder) {
        self.module_path.encode(enc);
        self.exports.encode(enc);
        self.interface_hash.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_interface_summary::InterfaceSummary { module_path: SharedCodec::decode(dec)?, exports: SharedCodec::decode(dec)?, interface_hash: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_kernel_type_name::KernelTypeName
impl SharedCodec for crate::std_kernel_type_name::KernelTypeName {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_kernel_type_name::KernelTypeName { name: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_literal_elaboration::LiteralElaboration
impl SharedCodec for crate::std_literal_elaboration::LiteralElaboration {
    fn encode(&self, enc: &mut Encoder) {
        self.source_kind.encode(enc);
        self.destination.encode(enc);
        self.homomorphism.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_literal_elaboration::LiteralElaboration { source_kind: SharedCodec::decode(dec)?, destination: SharedCodec::decode(dec)?, homomorphism: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_literal_elaboration::LiteralHomomorphism
impl SharedCodec for crate::std_literal_elaboration::LiteralHomomorphism {
    fn encode(&self, enc: &mut Encoder) {
        self.source_kind.encode(enc);
        self.destination.encode(enc);
        self.element.encode(enc);
        self.producer.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_literal_elaboration::LiteralHomomorphism { source_kind: SharedCodec::decode(dec)?, destination: SharedCodec::decode(dec)?, element: SharedCodec::decode(dec)?, producer: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_literal_elaboration::LiteralSourceKind
impl SharedCodec for crate::std_literal_elaboration::LiteralSourceKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_literal_elaboration::LiteralSourceKind::KernelIntLiteral => { enc.byte(0); }
            crate::std_literal_elaboration::LiteralSourceKind::KernelStringLiteral => { enc.byte(1); }
            crate::std_literal_elaboration::LiteralSourceKind::KernelFloatLiteral => { enc.byte(2); }
            crate::std_literal_elaboration::LiteralSourceKind::KernelBoolLiteral => { enc.byte(3); }
            crate::std_literal_elaboration::LiteralSourceKind::KernelSymbolLiteral => { enc.byte(4); }
            crate::std_literal_elaboration::LiteralSourceKind::KernelNullLiteral => { enc.byte(5); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(6, "LiteralSourceKind")? {
            0 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelIntLiteral),
            1 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelStringLiteral),
            2 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelFloatLiteral),
            3 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelBoolLiteral),
            4 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelSymbolLiteral),
            5 => Ok(crate::std_literal_elaboration::LiteralSourceKind::KernelNullLiteral),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "LiteralSourceKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_literal_elaboration::LiteralUnfolding
impl SharedCodec for crate::std_literal_elaboration::LiteralUnfolding {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_literal_elaboration::LiteralUnfolding::PeanoUnfold { zero, succ, prev_field } => { enc.byte(0); zero.encode(enc); succ.encode(enc); prev_field.encode(enc); }
            crate::std_literal_elaboration::LiteralUnfolding::UnicodeScalarSequenceUnfold => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "LiteralUnfolding")? {
            0 => Ok(crate::std_literal_elaboration::LiteralUnfolding::PeanoUnfold { zero: SharedCodec::decode(dec)?, succ: SharedCodec::decode(dec)?, prev_field: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_literal_elaboration::LiteralUnfolding::UnicodeScalarSequenceUnfold),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "LiteralUnfolding" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::AuthoredTokenOrdinalSpace
impl SharedCodec for crate::std_occurrence_identity::AuthoredTokenOrdinalSpace {
    fn encode(&self, enc: &mut Encoder) {
        self.allocator.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::AuthoredTokenOrdinalSpace { allocator: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::DeclarationOccurrence
impl SharedCodec for crate::std_occurrence_identity::DeclarationOccurrence {
    fn encode(&self, enc: &mut Encoder) {
        self.occurrence.encode(enc);
        self.containment.encode(enc);
        self.category.encode(enc);
        self.diagnostic_span.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::DeclarationOccurrence { occurrence: SharedCodec::decode(dec)?, containment: SharedCodec::decode(dec)?, category: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::NodeOccurrenceIdentity
impl SharedCodec for crate::std_occurrence_identity::NodeOccurrenceIdentity {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic => { enc.byte(0); }
            crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceMinted { id } => { enc.byte(1); id.encode(enc); }
            crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceProjected { id, caused_by } => { enc.byte(2); id.encode(enc); caused_by.encode(enc); }
            crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrencePending { caused_by } => { enc.byte(3); caused_by.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "NodeOccurrenceIdentity")? {
            0 => Ok(crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic),
            1 => Ok(crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceMinted { id: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceProjected { id: SharedCodec::decode(dec)?, caused_by: SharedCodec::decode(dec)? }),
            3 => Ok(crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrencePending { caused_by: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "NodeOccurrenceIdentity" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceCategory
impl SharedCodec for crate::std_occurrence_identity::OccurrenceCategory {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_occurrence_identity::OccurrenceCategory::LexicalValueOccurrence => { enc.byte(0); }
            crate::std_occurrence_identity::OccurrenceCategory::TypeOccurrence => { enc.byte(1); }
            crate::std_occurrence_identity::OccurrenceCategory::CallableOccurrence => { enc.byte(2); }
            crate::std_occurrence_identity::OccurrenceCategory::ConstructorOccurrence => { enc.byte(3); }
            crate::std_occurrence_identity::OccurrenceCategory::NamespaceSegmentOccurrence => { enc.byte(4); }
            crate::std_occurrence_identity::OccurrenceCategory::FieldOccurrence => { enc.byte(5); }
            crate::std_occurrence_identity::OccurrenceCategory::MethodOccurrence => { enc.byte(6); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(7, "OccurrenceCategory")? {
            0 => Ok(crate::std_occurrence_identity::OccurrenceCategory::LexicalValueOccurrence),
            1 => Ok(crate::std_occurrence_identity::OccurrenceCategory::TypeOccurrence),
            2 => Ok(crate::std_occurrence_identity::OccurrenceCategory::CallableOccurrence),
            3 => Ok(crate::std_occurrence_identity::OccurrenceCategory::ConstructorOccurrence),
            4 => Ok(crate::std_occurrence_identity::OccurrenceCategory::NamespaceSegmentOccurrence),
            5 => Ok(crate::std_occurrence_identity::OccurrenceCategory::FieldOccurrence),
            6 => Ok(crate::std_occurrence_identity::OccurrenceCategory::MethodOccurrence),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "OccurrenceCategory" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceContainmentPath
impl SharedCodec for crate::std_occurrence_identity::OccurrenceContainmentPath {
    fn encode(&self, enc: &mut Encoder) {
        self.ancestors.encode(enc);
        self.terminal.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceContainmentPath { ancestors: SharedCodec::decode(dec)?, terminal: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceId
impl SharedCodec for crate::std_occurrence_identity::OccurrenceId {
    fn encode(&self, enc: &mut Encoder) {
        self.value.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceId { value: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceIdAllocator
impl SharedCodec for crate::std_occurrence_identity::OccurrenceIdAllocator {
    fn encode(&self, enc: &mut Encoder) {
        self.next_id.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceIdAllocator { next_id: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceIndex
impl SharedCodec for crate::std_occurrence_identity::OccurrenceIndex {
    fn encode(&self, enc: &mut Encoder) {
        self.entries.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceIndex { entries: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceIndexEntry
impl SharedCodec for crate::std_occurrence_identity::OccurrenceIndexEntry {
    fn encode(&self, enc: &mut Encoder) {
        self.projection.encode(enc);
        self.containment.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceIndexEntry { projection: SharedCodec::decode(dec)?, containment: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceProjection
impl SharedCodec for crate::std_occurrence_identity::OccurrenceProjection {
    fn encode(&self, enc: &mut Encoder) {
        self.occurrence.encode(enc);
        self.authored_name.encode(enc);
        self.diagnostic_span.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceProjection { occurrence: SharedCodec::decode(dec)?, authored_name: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceRole
impl SharedCodec for crate::std_occurrence_identity::OccurrenceRole {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_occurrence_identity::OccurrenceRole::DeclarationRole => { enc.byte(0); }
            crate::std_occurrence_identity::OccurrenceRole::ReferenceRole => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "OccurrenceRole")? {
            0 => Ok(crate::std_occurrence_identity::OccurrenceRole::DeclarationRole),
            1 => Ok(crate::std_occurrence_identity::OccurrenceRole::ReferenceRole),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "OccurrenceRole" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceTransport
impl SharedCodec for crate::std_occurrence_identity::OccurrenceTransport {
    fn encode(&self, enc: &mut Encoder) {
        self.index.encode(enc);
        self.declarations.encode(enc);
        self.references.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::OccurrenceTransport { index: SharedCodec::decode(dec)?, declarations: SharedCodec::decode(dec)?, references: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::OccurrenceTransportRefusal
impl SharedCodec for crate::std_occurrence_identity::OccurrenceTransportRefusal {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_occurrence_identity::OccurrenceTransportRefusal::MissingAuthoredOccurrenceIdentity { diagnostic_span } => { enc.byte(0); diagnostic_span.encode(enc); }
            crate::std_occurrence_identity::OccurrenceTransportRefusal::DuplicateAuthoredOccurrenceIdentity { occurrence, diagnostic_span } => { enc.byte(1); occurrence.encode(enc); diagnostic_span.encode(enc); }
            crate::std_occurrence_identity::OccurrenceTransportRefusal::DuplicateSuppliedCandidateIdentity { occurrence, diagnostic_span } => { enc.byte(2); occurrence.encode(enc); diagnostic_span.encode(enc); }
            crate::std_occurrence_identity::OccurrenceTransportRefusal::InconsistentOccurrenceContainment { occurrence, diagnostic_span } => { enc.byte(3); occurrence.encode(enc); diagnostic_span.encode(enc); }
            crate::std_occurrence_identity::OccurrenceTransportRefusal::WrongOccurrenceRole { occurrence, expected, observed, diagnostic_span } => { enc.byte(4); occurrence.encode(enc); expected.encode(enc); observed.encode(enc); diagnostic_span.encode(enc); }
            crate::std_occurrence_identity::OccurrenceTransportRefusal::UnknownOccurrenceIdentity { occurrence } => { enc.byte(5); occurrence.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(6, "OccurrenceTransportRefusal")? {
            0 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::MissingAuthoredOccurrenceIdentity { diagnostic_span: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::DuplicateAuthoredOccurrenceIdentity { occurrence: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::DuplicateSuppliedCandidateIdentity { occurrence: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? }),
            3 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::InconsistentOccurrenceContainment { occurrence: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? }),
            4 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::WrongOccurrenceRole { occurrence: SharedCodec::decode(dec)?, expected: SharedCodec::decode(dec)?, observed: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? }),
            5 => Ok(crate::std_occurrence_identity::OccurrenceTransportRefusal::UnknownOccurrenceIdentity { occurrence: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "OccurrenceTransportRefusal" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::ReferenceOccurrence
impl SharedCodec for crate::std_occurrence_identity::ReferenceOccurrence {
    fn encode(&self, enc: &mut Encoder) {
        self.occurrence.encode(enc);
        self.containment.encode(enc);
        self.category.encode(enc);
        self.diagnostic_span.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::ReferenceOccurrence { occurrence: SharedCodec::decode(dec)?, containment: SharedCodec::decode(dec)?, category: SharedCodec::decode(dec)?, diagnostic_span: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_occurrence_identity::ScopedOccurrenceRef
impl SharedCodec for crate::std_occurrence_identity::ScopedOccurrenceRef {
    fn encode(&self, enc: &mut Encoder) {
        self.scope.encode(enc);
        self.occurrence.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_occurrence_identity::ScopedOccurrenceRef { scope: SharedCodec::decode(dec)?, occurrence: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_operator_realization::OperandDeclaration
impl SharedCodec for crate::std_operator_realization::OperandDeclaration {
    fn encode(&self, enc: &mut Encoder) {
        self.declaration.encode(enc);
        self.provenance.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_operator_realization::OperandDeclaration { declaration: SharedCodec::decode(dec)?, provenance: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for std_syntax::AlgebraFieldKind
impl SharedCodec for crate::std_syntax::AlgebraFieldKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_syntax::AlgebraFieldKind::AlgAdd => { enc.byte(0); }
            crate::std_syntax::AlgebraFieldKind::AlgMul => { enc.byte(1); }
            crate::std_syntax::AlgebraFieldKind::AlgReciprocal => { enc.byte(2); }
            crate::std_syntax::AlgebraFieldKind::AlgQuotient => { enc.byte(3); }
            crate::std_syntax::AlgebraFieldKind::AlgRemainder => { enc.byte(4); }
            crate::std_syntax::AlgebraFieldKind::AlgCompare => { enc.byte(5); }
            crate::std_syntax::AlgebraFieldKind::AlgMeet => { enc.byte(6); }
            crate::std_syntax::AlgebraFieldKind::AlgJoin => { enc.byte(7); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(8, "AlgebraFieldKind")? {
            0 => Ok(crate::std_syntax::AlgebraFieldKind::AlgAdd),
            1 => Ok(crate::std_syntax::AlgebraFieldKind::AlgMul),
            2 => Ok(crate::std_syntax::AlgebraFieldKind::AlgReciprocal),
            3 => Ok(crate::std_syntax::AlgebraFieldKind::AlgQuotient),
            4 => Ok(crate::std_syntax::AlgebraFieldKind::AlgRemainder),
            5 => Ok(crate::std_syntax::AlgebraFieldKind::AlgCompare),
            6 => Ok(crate::std_syntax::AlgebraFieldKind::AlgMeet),
            7 => Ok(crate::std_syntax::AlgebraFieldKind::AlgJoin),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "AlgebraFieldKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_syntax::BinOp
impl SharedCodec for crate::std_syntax::BinOp {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_syntax::BinOp::Add => { enc.byte(0); }
            crate::std_syntax::BinOp::Sub => { enc.byte(1); }
            crate::std_syntax::BinOp::Mul => { enc.byte(2); }
            crate::std_syntax::BinOp::Div => { enc.byte(3); }
            crate::std_syntax::BinOp::Mod => { enc.byte(4); }
            crate::std_syntax::BinOp::Eq => { enc.byte(5); }
            crate::std_syntax::BinOp::Ne => { enc.byte(6); }
            crate::std_syntax::BinOp::Lt => { enc.byte(7); }
            crate::std_syntax::BinOp::Gt => { enc.byte(8); }
            crate::std_syntax::BinOp::Le => { enc.byte(9); }
            crate::std_syntax::BinOp::Ge => { enc.byte(10); }
            crate::std_syntax::BinOp::And => { enc.byte(11); }
            crate::std_syntax::BinOp::Or => { enc.byte(12); }
            crate::std_syntax::BinOp::NullCoalesce => { enc.byte(13); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(14, "BinOp")? {
            0 => Ok(crate::std_syntax::BinOp::Add),
            1 => Ok(crate::std_syntax::BinOp::Sub),
            2 => Ok(crate::std_syntax::BinOp::Mul),
            3 => Ok(crate::std_syntax::BinOp::Div),
            4 => Ok(crate::std_syntax::BinOp::Mod),
            5 => Ok(crate::std_syntax::BinOp::Eq),
            6 => Ok(crate::std_syntax::BinOp::Ne),
            7 => Ok(crate::std_syntax::BinOp::Lt),
            8 => Ok(crate::std_syntax::BinOp::Gt),
            9 => Ok(crate::std_syntax::BinOp::Le),
            10 => Ok(crate::std_syntax::BinOp::Ge),
            11 => Ok(crate::std_syntax::BinOp::And),
            12 => Ok(crate::std_syntax::BinOp::Or),
            13 => Ok(crate::std_syntax::BinOp::NullCoalesce),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "BinOp" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_syntax::LiteralValue
impl SharedCodec for crate::std_syntax::LiteralValue {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_syntax::LiteralValue::LitStr { value } => { enc.byte(0); value.encode(enc); }
            crate::std_syntax::LiteralValue::LitInt { value } => { enc.byte(1); value.encode(enc); }
            crate::std_syntax::LiteralValue::LitFloat { value } => { enc.byte(2); value.encode(enc); }
            crate::std_syntax::LiteralValue::LitBool { value } => { enc.byte(3); value.encode(enc); }
            crate::std_syntax::LiteralValue::LitNull => { enc.byte(4); }
            crate::std_syntax::LiteralValue::LitSymbol { value } => { enc.byte(5); value.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(6, "LiteralValue")? {
            0 => Ok(crate::std_syntax::LiteralValue::LitStr { value: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_syntax::LiteralValue::LitInt { value: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_syntax::LiteralValue::LitFloat { value: SharedCodec::decode(dec)? }),
            3 => Ok(crate::std_syntax::LiteralValue::LitBool { value: SharedCodec::decode(dec)? }),
            4 => Ok(crate::std_syntax::LiteralValue::LitNull),
            5 => Ok(crate::std_syntax::LiteralValue::LitSymbol { value: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "LiteralValue" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_target_representation::VariantParentIdentity
impl SharedCodec for crate::std_target_representation::VariantParentIdentity {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_target_representation::VariantParentIdentity::VariantParentIdentified { key } => { enc.byte(0); key.encode(enc); }
            crate::std_target_representation::VariantParentIdentity::VariantParentUnrecovered { cause } => { enc.byte(1); cause.encode(enc); }
            crate::std_target_representation::VariantParentIdentity::VariantParentBeforeInference => { enc.byte(2); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "VariantParentIdentity")? {
            0 => Ok(crate::std_target_representation::VariantParentIdentity::VariantParentIdentified { key: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_target_representation::VariantParentIdentity::VariantParentUnrecovered { cause: SharedCodec::decode(dec)? }),
            2 => Ok(crate::std_target_representation::VariantParentIdentity::VariantParentBeforeInference),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "VariantParentIdentity" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_target_representation::VariantParentKey
impl SharedCodec for crate::std_target_representation::VariantParentKey {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_target_representation::VariantParentKey::VariantParentDeclaration { declaration } => { enc.byte(0); declaration.encode(enc); }
            crate::std_target_representation::VariantParentKey::VariantParentKernelType { kernel_name } => { enc.byte(1); kernel_name.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "VariantParentKey")? {
            0 => Ok(crate::std_target_representation::VariantParentKey::VariantParentDeclaration { declaration: SharedCodec::decode(dec)? }),
            1 => Ok(crate::std_target_representation::VariantParentKey::VariantParentKernelType { kernel_name: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "VariantParentKey" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_termination::PositiveDescentAmount
impl SharedCodec for crate::std_termination::PositiveDescentAmount {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_termination::PositiveDescentAmount::OneStep => { enc.byte(0); }
            crate::std_termination::PositiveDescentAmount::AdditionalStep { previous } => { enc.byte(1); previous.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "PositiveDescentAmount")? {
            0 => Ok(crate::std_termination::PositiveDescentAmount::OneStep),
            1 => Ok(crate::std_termination::PositiveDescentAmount::AdditionalStep { previous: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "PositiveDescentAmount" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_termination::ProportionalDivisor
impl SharedCodec for crate::std_termination::ProportionalDivisor {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::std_termination::ProportionalDivisor::DivideByTwo => { enc.byte(0); }
            crate::std_termination::ProportionalDivisor::StrictlyLarger { inner } => { enc.byte(1); inner.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "ProportionalDivisor")? {
            0 => Ok(crate::std_termination::ProportionalDivisor::DivideByTwo),
            1 => Ok(crate::std_termination::ProportionalDivisor::StrictlyLarger { inner: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ProportionalDivisor" }),
        }
    }
}

// SHARED-CODEC PROBE impl for std_types::SourceSpan
impl SharedCodec for crate::std_types::SourceSpan {
    fn encode(&self, enc: &mut Encoder) {
        self.file.encode(enc);
        self.start.encode(enc);
        self.end.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::std_types::SourceSpan { file: SharedCodec::decode(dec)?, start: SharedCodec::decode(dec)?, end: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::GlobalBareCandidate
impl SharedCodec for crate::v1_compiler_infer_env::GlobalBareCandidate {
    fn encode(&self, enc: &mut Encoder) {
        self.module_path.encode(enc);
        self.binding.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::GlobalBareCandidate { module_path: SharedCodec::decode(dec)?, binding: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::GlobalBareLookupState
impl SharedCodec for crate::v1_compiler_infer_env::GlobalBareLookupState {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_infer_env::GlobalBareLookupState::GlobalBareUniqueBinding { module_path, binding } => { enc.byte(0); module_path.encode(enc); binding.encode(enc); }
            crate::v1_compiler_infer_env::GlobalBareLookupState::GlobalBareAmbiguousBinding { candidates } => { enc.byte(1); candidates.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "GlobalBareLookupState")? {
            0 => Ok(crate::v1_compiler_infer_env::GlobalBareLookupState::GlobalBareUniqueBinding { module_path: SharedCodec::decode(dec)?, binding: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_compiler_infer_env::GlobalBareLookupState::GlobalBareAmbiguousBinding { candidates: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "GlobalBareLookupState" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::ServiceCensusEntry
impl SharedCodec for crate::v1_compiler_infer_env::ServiceCensusEntry {
    fn encode(&self, enc: &mut Encoder) {
        self.module_path.encode(enc);
        self.item.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::ServiceCensusEntry { module_path: SharedCodec::decode(dec)?, item: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::SymbolIndex
impl SharedCodec for crate::v1_compiler_infer_env::SymbolIndex {
    fn encode(&self, enc: &mut Encoder) {
        self.entries.encode(enc);
        self.global_bare.encode(enc);
        self.services.encode(enc);
        self.transparent_alias_rep.encode(enc);
        self.alias_cycles.encode(enc);
        self.type_head_exposures.encode(enc);
        self.file_modules.encode(enc);
        self.module_named_imports.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::SymbolIndex { entries: SharedCodec::decode(dec)?, global_bare: SharedCodec::decode(dec)?, services: SharedCodec::decode(dec)?, transparent_alias_rep: SharedCodec::decode(dec)?, alias_cycles: SharedCodec::decode(dec)?, type_head_exposures: SharedCodec::decode(dec)?, file_modules: SharedCodec::decode(dec)?, module_named_imports: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::TypeBinding
impl SharedCodec for crate::v1_compiler_infer_env::TypeBinding {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.resolved.encode(enc);
        self.provenance.encode(enc);
        self.alias_rhs.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::TypeBinding { name: SharedCodec::decode(dec)?, resolved: SharedCodec::decode(dec)?, provenance: SharedCodec::decode(dec)?, alias_rhs: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::TypeEnv
impl SharedCodec for crate::v1_compiler_infer_env::TypeEnv {
    fn encode(&self, enc: &mut Encoder) {
        self.bindings.encode(enc);
        self.str_bindings.encode(enc);
        self.ancestry_str_bindings.encode(enc);
        self.parents.encode(enc);
        self.recursive_types.encode(enc);
        self.recursive_type_set.encode(enc);
        self.inductive_fields.encode(enc);
        self.source_indices.encode(enc);
        self.intern_table.encode(enc);
        self.source_visible_names.encode(enc);
        self.authored_import_names.encode(enc);
        self.symbol_index.encode(enc);
        self.module_path.encode(enc);
        self.unit_variant_index.encode(enc);
        self.unit_variant_index_observed.encode(enc);
        self.equality_by_target.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::TypeEnv { bindings: SharedCodec::decode(dec)?, str_bindings: SharedCodec::decode(dec)?, ancestry_str_bindings: SharedCodec::decode(dec)?, parents: SharedCodec::decode(dec)?, recursive_types: SharedCodec::decode(dec)?, recursive_type_set: SharedCodec::decode(dec)?, inductive_fields: SharedCodec::decode(dec)?, source_indices: SharedCodec::decode(dec)?, intern_table: SharedCodec::decode(dec)?, source_visible_names: SharedCodec::decode(dec)?, authored_import_names: SharedCodec::decode(dec)?, symbol_index: SharedCodec::decode(dec)?, module_path: SharedCodec::decode(dec)?, unit_variant_index: SharedCodec::decode(dec)?, unit_variant_index_observed: SharedCodec::decode(dec)?, equality_by_target: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::TypeEnvCache
impl SharedCodec for crate::v1_compiler_infer_env::TypeEnvCache {
    fn encode(&self, enc: &mut Encoder) {
        self.deps_map.encode(enc);
        self.str_bindings.encode(enc);
        self.cycle_set_str.encode(enc);
        self.variant_locals.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::TypeEnvCache { deps_map: SharedCodec::decode(dec)?, str_bindings: SharedCodec::decode(dec)?, cycle_set_str: SharedCodec::decode(dec)?, variant_locals: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_env::UnitVariantContribution
impl SharedCodec for crate::v1_compiler_infer_env::UnitVariantContribution {
    fn encode(&self, enc: &mut Encoder) {
        self.count.encode(enc);
        self.variant.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_env::UnitVariantContribution { count: SharedCodec::decode(dec)?, variant: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ItemInfo
impl SharedCodec for crate::v1_compiler_infer_items::ItemInfo {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.module_name.encode(enc);
        self.kind.encode(enc);
        self.service_names.encode(enc);
        self.resource_requirements.encode(enc);
        self.params.encode(enc);
        self.is_self_recursive.encode(enc);
        self.has_non_tail_self_call.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_items::ItemInfo { name: SharedCodec::decode(dec)?, module_name: SharedCodec::decode(dec)?, kind: SharedCodec::decode(dec)?, service_names: SharedCodec::decode(dec)?, resource_requirements: SharedCodec::decode(dec)?, params: SharedCodec::decode(dec)?, is_self_recursive: SharedCodec::decode(dec)?, has_non_tail_self_call: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ItemKind
impl SharedCodec for crate::v1_compiler_infer_items::ItemKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_infer_items::ItemKind::FnItem => { enc.byte(0); }
            crate::v1_compiler_infer_items::ItemKind::TypeItem => { enc.byte(1); }
            crate::v1_compiler_infer_items::ItemKind::DataItem => { enc.byte(2); }
            crate::v1_compiler_infer_items::ItemKind::ServiceItem => { enc.byte(3); }
            crate::v1_compiler_infer_items::ItemKind::ResourceItem => { enc.byte(4); }
            crate::v1_compiler_infer_items::ItemKind::OtherItem => { enc.byte(5); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(6, "ItemKind")? {
            0 => Ok(crate::v1_compiler_infer_items::ItemKind::FnItem),
            1 => Ok(crate::v1_compiler_infer_items::ItemKind::TypeItem),
            2 => Ok(crate::v1_compiler_infer_items::ItemKind::DataItem),
            3 => Ok(crate::v1_compiler_infer_items::ItemKind::ServiceItem),
            4 => Ok(crate::v1_compiler_infer_items::ItemKind::ResourceItem),
            5 => Ok(crate::v1_compiler_infer_items::ItemKind::OtherItem),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ItemKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ModuleInterface
impl SharedCodec for crate::v1_compiler_infer_items::ModuleInterface {
    fn encode(&self, enc: &mut Encoder) {
        self.summary.encode(enc);
        self.env.encode(enc);
        self.cache.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_items::ModuleInterface { summary: SharedCodec::decode(dec)?, env: SharedCodec::decode(dec)?, cache: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ModuleTypecheckProgress
impl SharedCodec for crate::v1_compiler_infer_items::ModuleTypecheckProgress {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_infer_items::ModuleTypecheckProgress::ItemsChecked => { enc.byte(0); }
            crate::v1_compiler_infer_items::ModuleTypecheckProgress::AbandonedBeforeItems => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "ModuleTypecheckProgress")? {
            0 => Ok(crate::v1_compiler_infer_items::ModuleTypecheckProgress::ItemsChecked),
            1 => Ok(crate::v1_compiler_infer_items::ModuleTypecheckProgress::AbandonedBeforeItems),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ModuleTypecheckProgress" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ResolvedGraph
impl SharedCodec for crate::v1_compiler_infer_items::ResolvedGraph {
    fn encode(&self, enc: &mut Encoder) {
        self.modules.encode(enc);
        self.item_registry.encode(enc);
        self.item_leaf_owner_modules.encode(enc);
        self.diagnostics.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_items::ResolvedGraph { modules: SharedCodec::decode(dec)?, item_registry: SharedCodec::decode(dec)?, item_leaf_owner_modules: SharedCodec::decode(dec)?, diagnostics: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::ResourceRequirement
impl SharedCodec for crate::v1_compiler_infer_items::ResourceRequirement {
    fn encode(&self, enc: &mut Encoder) {
        self.binding_name.encode(enc);
        self.resource.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_items::ResourceRequirement { binding_name: SharedCodec::decode(dec)?, resource: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_items::TypedModule
impl SharedCodec for crate::v1_compiler_infer_items::TypedModule {
    fn encode(&self, enc: &mut Encoder) {
        self.module.encode(enc);
        self.items.encode(enc);
        self.progress.encode(enc);
        self.type_env.encode(enc);
        self.type_env_cache.encode(enc);
        self.interface.encode(enc);
        self.func_env.encode(enc);
        self.item_registry.encode(enc);
        self.occurrence_transport.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_items::TypedModule { module: SharedCodec::decode(dec)?, items: SharedCodec::decode(dec)?, progress: SharedCodec::decode(dec)?, type_env: SharedCodec::decode(dec)?, type_env_cache: SharedCodec::decode(dec)?, interface: SharedCodec::decode(dec)?, func_env: SharedCodec::decode(dec)?, item_registry: SharedCodec::decode(dec)?, occurrence_transport: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_sigs::ResolvedFormals
impl SharedCodec for crate::v1_compiler_infer_sigs::ResolvedFormals {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_infer_sigs::ResolvedFormals::DeclarationBoundFormals { formals } => { enc.byte(0); formals.encode(enc); }
            crate::v1_compiler_infer_sigs::ResolvedFormals::KernelGroundedFormals { formals } => { enc.byte(1); formals.encode(enc); }
            crate::v1_compiler_infer_sigs::ResolvedFormals::LocalFormalsAwaitingModuleContext => { enc.byte(2); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "ResolvedFormals")? {
            0 => Ok(crate::v1_compiler_infer_sigs::ResolvedFormals::DeclarationBoundFormals { formals: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_compiler_infer_sigs::ResolvedFormals::KernelGroundedFormals { formals: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_compiler_infer_sigs::ResolvedFormals::LocalFormalsAwaitingModuleContext),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ResolvedFormals" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_sigs::ResolvedFuncEnv
impl SharedCodec for crate::v1_compiler_infer_sigs::ResolvedFuncEnv {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.local.encode(enc);
        self.parents.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_sigs::ResolvedFuncEnv { name: SharedCodec::decode(dec)?, local: SharedCodec::decode(dec)?, parents: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_infer_sigs::ResolvedFuncSig
impl SharedCodec for crate::v1_compiler_infer_sigs::ResolvedFuncSig {
    fn encode(&self, enc: &mut Encoder) {
        self.name.encode(enc);
        self.params.encode(enc);
        self.resolved_formals.encode(enc);
        self.inferred.encode(enc);
        self.output_provenance.encode(enc);
        self.variant_provenance.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_compiler_infer_sigs::ResolvedFuncSig { name: SharedCodec::decode(dec)?, params: SharedCodec::decode(dec)?, resolved_formals: SharedCodec::decode(dec)?, inferred: SharedCodec::decode(dec)?, output_provenance: SharedCodec::decode(dec)?, variant_provenance: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_type_head_exposure::TypeHeadExposure
impl SharedCodec for crate::v1_compiler_type_head_exposure::TypeHeadExposure {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_type_head_exposure::TypeHeadExposure::ExposedTypeHead { view } => { enc.byte(0); view.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadExposure::OpaqueTypeHead { type_identity } => { enc.byte(1); type_identity.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadExposure::StuckTypeHead { cause } => { enc.byte(2); cause.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadExposure::MalformedApplicationHead { cause } => { enc.byte(3); cause.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "TypeHeadExposure")? {
            0 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadExposure::ExposedTypeHead { view: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadExposure::OpaqueTypeHead { type_identity: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadExposure::StuckTypeHead { cause: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadExposure::MalformedApplicationHead { cause: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "TypeHeadExposure" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_compiler_type_head_exposure::TypeHeadView
impl SharedCodec for crate::v1_compiler_type_head_exposure::TypeHeadView {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_compiler_type_head_exposure::TypeHeadView::KernelScalarHead { type_identity } => { enc.byte(0); type_identity.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadView::ApplicationHead { constructor_identity, argument_identities } => { enc.byte(1); constructor_identity.encode(enc); argument_identities.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadView::ProductHead { type_identity } => { enc.byte(2); type_identity.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadView::CoproductHead { type_identity } => { enc.byte(3); type_identity.encode(enc); }
            crate::v1_compiler_type_head_exposure::TypeHeadView::CallableHead { type_identity } => { enc.byte(4); type_identity.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(5, "TypeHeadView")? {
            0 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadView::KernelScalarHead { type_identity: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadView::ApplicationHead { constructor_identity: SharedCodec::decode(dec)?, argument_identities: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadView::ProductHead { type_identity: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadView::CoproductHead { type_identity: SharedCodec::decode(dec)? }),
            4 => Ok(crate::v1_compiler_type_head_exposure::TypeHeadView::CallableHead { type_identity: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "TypeHeadView" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::CallSemantics
impl SharedCodec for crate::v1_std_core::CallSemantics {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::CallSemantics::PlainCallSemantics { target } => { enc.byte(0); target.encode(enc); }
            crate::v1_std_core::CallSemantics::ResolvedDirectCallSemantics { target, application_plan } => { enc.byte(1); target.encode(enc); application_plan.encode(enc); }
            crate::v1_std_core::CallSemantics::LookupCallSemantics { target } => { enc.byte(2); target.encode(enc); }
            crate::v1_std_core::CallSemantics::FunctionValueCallSemantics => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "CallSemantics")? {
            0 => Ok(crate::v1_std_core::CallSemantics::PlainCallSemantics { target: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::CallSemantics::ResolvedDirectCallSemantics { target: SharedCodec::decode(dec)?, application_plan: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::CallSemantics::LookupCallSemantics { target: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::CallSemantics::FunctionValueCallSemantics),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "CallSemantics" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::CallTargetIdentity
impl SharedCodec for crate::v1_std_core::CallTargetIdentity {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::CallTargetIdentity::RuntimePrimitiveCall { primitive_name, projected_from } => { enc.byte(0); primitive_name.encode(enc); projected_from.encode(enc); }
            crate::v1_std_core::CallTargetIdentity::SourceDeclarationCall { owner_module_path, decl_name } => { enc.byte(1); owner_module_path.encode(enc); decl_name.encode(enc); }
            crate::v1_std_core::CallTargetIdentity::LocallyBoundCall { name } => { enc.byte(2); name.encode(enc); }
            crate::v1_std_core::CallTargetIdentity::CallableTargetUndetermined => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "CallTargetIdentity")? {
            0 => Ok(crate::v1_std_core::CallTargetIdentity::RuntimePrimitiveCall { primitive_name: SharedCodec::decode(dec)?, projected_from: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::CallTargetIdentity::SourceDeclarationCall { owner_module_path: SharedCodec::decode(dec)?, decl_name: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::CallTargetIdentity::LocallyBoundCall { name: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::CallTargetIdentity::CallableTargetUndetermined),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "CallTargetIdentity" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::Cardinality
impl SharedCodec for crate::v1_std_core::Cardinality {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::Cardinality::Required => { enc.byte(0); }
            crate::v1_std_core::Cardinality::CardOptional => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "Cardinality")? {
            0 => Ok(crate::v1_std_core::Cardinality::Required),
            1 => Ok(crate::v1_std_core::Cardinality::CardOptional),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "Cardinality" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::CompilerDiagnostic
impl SharedCodec for crate::v1_std_core::CompilerDiagnostic {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::CompilerDiagnostic::UnresolvedImport { module_path, importing_module, span } => { enc.byte(0); module_path.encode(enc); importing_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MissingExport { name, module_path, importing_module, span } => { enc.byte(1); name.encode(enc); module_path.encode(enc); importing_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ImportShadowedByLocalDefinition { name, module_path, importing_module, span } => { enc.byte(2); name.encode(enc); module_path.encode(enc); importing_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ImportCollidesWithKernelName { name, module_path, importing_module, kernel_declaration_module, span } => { enc.byte(3); name.encode(enc); module_path.encode(enc); importing_module.encode(enc); kernel_declaration_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::KernelMintDeclarationAmbiguousAtImport { name, module_path, importing_module, row_count, span } => { enc.byte(4); name.encode(enc); module_path.encode(enc); importing_module.encode(enc); row_count.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::UnresolvedType { name, span } => { enc.byte(5); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::UnresolvedQualifiedReference { path, span } => { enc.byte(6); path.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeRefMeasureBindingDisagreement { name, production_route, span } => { enc.byte(7); name.encode(enc); production_route.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { name, span } => { enc.byte(8); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeMismatch { expected, got, span } => { enc.byte(9); expected.encode(enc); got.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ArityMismatch { name, expected, got, span } => { enc.byte(10); name.encode(enc); expected.encode(enc); got.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::VariantNotFound { variant, type_name, span } => { enc.byte(11); variant.encode(enc); type_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::FieldNotFound { field, type_name, span } => { enc.byte(12); field.encode(enc); type_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MethodNotFound { method, receiver_type, span } => { enc.byte(13); method.encode(enc); receiver_type.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MethodExistenceUndecided { method, receiver_type, span } => { enc.byte(14); method.encode(enc); receiver_type.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MethodExistenceFrontierAdmitted { method, receiver_type, trigger, span } => { enc.byte(15); method.encode(enc); receiver_type.encode(enc); trigger.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ReceiverTypeUnestablished { method, span } => { enc.byte(16); method.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TextRepresentationUnidentifiedAtBoundary { position, span } => { enc.byte(17); position.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TextCrossingHasNoImplicitRoute { expected, got, route, span } => { enc.byte(18); expected.encode(enc); got.encode(enc); route.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::GeneratedProviderUnavailable { declaration, cause, span } => { enc.byte(19); declaration.encode(enc); cause.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::AlgebraApplicationEvidenceUnavailable { receiver_type, argument_index, span } => { enc.byte(20); receiver_type.encode(enc); argument_index.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::FrontierOccurrenceBudgetExceeded { method, receiver_type, declared, observed, span } => { enc.byte(21); method.encode(enc); receiver_type.encode(enc); declared.encode(enc); observed.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TestCodeReferenced { referrer, target, span } => { enc.byte(22); referrer.encode(enc); target.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MissingField { field, type_name, span } => { enc.byte(23); field.encode(enc); type_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::SiblingOperandEffectOrderUndetermined { construct, first_operand, second_operand, span } => { enc.byte(24); construct.encode(enc); first_operand.encode(enc); second_operand.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::PresentArmScrutineeTypeUnresolved { pattern, span } => { enc.byte(25); pattern.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::NonExhaustiveMatch { missing, span } => { enc.byte(26); missing.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CircularDependency { modules, span } => { enc.byte(27); modules.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DuplicateModule { name, span } => { enc.byte(28); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeAliasCycle { members, span } => { enc.byte(29); members.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DuplicateDeclaration { module_name, name, span } => { enc.byte(30); module_name.encode(enc); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::MissingAnnotation { fn_name, what, span } => { enc.byte(31); fn_name.encode(enc); what.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ParseError { message, span } => { enc.byte(32); message.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::InternalError { message, span } => { enc.byte(33); message.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ComplexityUnknown { func_name, reason, span } => { enc.byte(34); func_name.encode(enc); reason.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::WhereRefinementUnenforced { predicate, formal_type, reason, span } => { enc.byte(35); predicate.encode(enc); formal_type.encode(enc); reason.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::VariantCollision { variant, enum1, enum2, span } => { enc.byte(36); variant.encode(enc); enum1.encode(enc); enum2.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::SoleConstructorViolation { type_name, span } => { enc.byte(37); type_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::KernelMintShapeMismatch { declaration_name, cause, span } => { enc.byte(38); declaration_name.encode(enc); cause.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::OptionalCastNotEliminated { source_type, target_type, span } => { enc.byte(39); source_type.encode(enc); target_type.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::BareNoneNotAdmittedByFieldType { field, type_name, declared_type, span } => { enc.byte(40); field.encode(enc); type_name.encode(enc); declared_type.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ConstructorCallAdmissionRefused { constructor_module_path, constructor_decl_name, caller_module_path, caller_decl_name, permitted_callers, span } => { enc.byte(41); constructor_module_path.encode(enc); constructor_decl_name.encode(enc); caller_module_path.encode(enc); caller_decl_name.encode(enc); permitted_callers.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::AdmitCallersEntryNotDeclRef { constructor_decl_name, span } => { enc.byte(42); constructor_decl_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DeclaredTypeNotInhabited { position, expected, got, span } => { enc.byte(43); position.encode(enc); expected.encode(enc); got.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DeclaredTypeInhabitanceUndecided { position, reason, span } => { enc.byte(44); position.encode(enc); reason.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DeclaredTypeInhabitanceUnmodeled { position, span } => { enc.byte(45); position.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ArithmeticWithoutCarrier { operation, operands, span } => { enc.byte(46); operation.encode(enc); operands.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ArithmeticAmbiguousCarrier { operation, candidates, span } => { enc.byte(47); operation.encode(enc); candidates.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ArithmeticUndecidedCarrier { operation, span } => { enc.byte(48); operation.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::UnlistedImportUse { name, span } => { enc.byte(49); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ReferenceDerivedImportProviderUnknown { name, referencing_module, span } => { enc.byte(50); name.encode(enc); referencing_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ReferenceDerivedImportExportUnproven { name, referencing_module, provider_module, span } => { enc.byte(51); name.encode(enc); referencing_module.encode(enc); provider_module.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::UnlistedVariantValueUse { name, span } => { enc.byte(52); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::AmbiguousReference { name, candidates, span } => { enc.byte(53); name.encode(enc); candidates.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::AmbiguousAnonymousRecordLiteral { candidates, span } => { enc.byte(54); candidates.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EffectfulSelfRecursionUnrealized { name, span } => { enc.byte(55); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ModuleFilenameCollision { filename, modules, span } => { enc.byte(56); filename.encode(enc); modules.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EmittedSymbolCollision { symbol, identities, span } => { enc.byte(57); symbol.encode(enc); identities.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::NativeEffectRealizationRefused { entry, refusals, span } => { enc.byte(58); entry.encode(enc); refusals.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::NativeIngressProgramRefused { program, reasons, span } => { enc.byte(59); program.encode(enc); reasons.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EffectSummaryIncompleteAtFunctionValue { caller, span } => { enc.byte(60); caller.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EffectSummaryIncompleteAtLocalBinding { caller, name, span } => { enc.byte(61); caller.encode(enc); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CallArgumentNameUnknown { callee, argument, declared, span } => { enc.byte(62); callee.encode(enc); argument.encode(enc); declared.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CallPositionalSurplus { callee, supplied, capacity, span } => { enc.byte(63); callee.encode(enc); supplied.encode(enc); capacity.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CallArgumentDuplicate { callee, argument, span } => { enc.byte(64); callee.encode(enc); argument.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CallPositionalDeficit { callee, parameter, supplied, required, span } => { enc.byte(65); callee.encode(enc); parameter.encode(enc); supplied.encode(enc); required.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CallNamedArgOnFunctionValue { callee, argument, span } => { enc.byte(66); callee.encode(enc); argument.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EqualityOnFunctionMember { type_name, member, span } => { enc.byte(67); type_name.encode(enc); member.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EqualityMemberUnjudgeable { type_name, member, span } => { enc.byte(68); type_name.encode(enc); member.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EqualityOnInadmissibleType { type_name, span } => { enc.byte(69); type_name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EqualityOptionalityMismatch { optional_side, span } => { enc.byte(70); optional_side.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::EqualityInstantiationBlindGenericSite { operand_type, declaration, span } => { enc.byte(71); operand_type.encode(enc); declaration.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CollectionKeyReachesEqualityRoute { key_type, declaration, span } => { enc.byte(72); key_type.encode(enc); declaration.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeArgumentArityMismatch { type_name, supplied, declared, span } => { enc.byte(73); type_name.encode(enc); supplied.encode(enc); declared.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeArgumentKindMismatch { type_name, param_name, kind_name, supplied, span } => { enc.byte(74); type_name.encode(enc); param_name.encode(enc); kind_name.encode(enc); supplied.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeParameterInValuePosition { name, span } => { enc.byte(75); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::OccurrenceTransportViolation { refusal } => { enc.byte(76); refusal.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ContainerSpellingUnrecognized { name, container_leaf, span } => { enc.byte(77); name.encode(enc); container_leaf.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::ServiceConfigReferenceJudgmentDeferred { field, referenced_name, trigger, span } => { enc.byte(78); field.encode(enc); referenced_name.encode(enc); trigger.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TransportEmissionNotModeled { transport_kind, service, operation, declaring_module, target, missing_realization_fact, span } => { enc.byte(79); transport_kind.encode(enc); service.encode(enc); operation.encode(enc); declaring_module.encode(enc); target.encode(enc); missing_realization_fact.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::CastRealizationRefused { target, missing_realization_fact, span } => { enc.byte(80); target.encode(enc); missing_realization_fact.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::RefinementCastRefused { source, target, span } => { enc.byte(81); source.encode(enc); target.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::TypeNameCarriesNoRecordConstructor { type_name, declared_variants, span } => { enc.byte(82); type_name.encode(enc); declared_variants.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationGap { reader, target_module, name, span } => { enc.byte(83); reader.encode(enc); target_module.encode(enc); name.encode(enc); span.encode(enc); }
            crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationProfile { grain, modules, modules_realized, declarations, declarations_realized, gaps, summary, span } => { enc.byte(84); grain.encode(enc); modules.encode(enc); modules_realized.encode(enc); declarations.encode(enc); declarations_realized.encode(enc); gaps.encode(enc); summary.encode(enc); span.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(85, "CompilerDiagnostic")? {
            0 => Ok(crate::v1_std_core::CompilerDiagnostic::UnresolvedImport { module_path: SharedCodec::decode(dec)?, importing_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::CompilerDiagnostic::MissingExport { name: SharedCodec::decode(dec)?, module_path: SharedCodec::decode(dec)?, importing_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::CompilerDiagnostic::ImportShadowedByLocalDefinition { name: SharedCodec::decode(dec)?, module_path: SharedCodec::decode(dec)?, importing_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::CompilerDiagnostic::ImportCollidesWithKernelName { name: SharedCodec::decode(dec)?, module_path: SharedCodec::decode(dec)?, importing_module: SharedCodec::decode(dec)?, kernel_declaration_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            4 => Ok(crate::v1_std_core::CompilerDiagnostic::KernelMintDeclarationAmbiguousAtImport { name: SharedCodec::decode(dec)?, module_path: SharedCodec::decode(dec)?, importing_module: SharedCodec::decode(dec)?, row_count: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            5 => Ok(crate::v1_std_core::CompilerDiagnostic::UnresolvedType { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            6 => Ok(crate::v1_std_core::CompilerDiagnostic::UnresolvedQualifiedReference { path: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            7 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeRefMeasureBindingDisagreement { name: SharedCodec::decode(dec)?, production_route: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            8 => Ok(crate::v1_std_core::CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            9 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeMismatch { expected: SharedCodec::decode(dec)?, got: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            10 => Ok(crate::v1_std_core::CompilerDiagnostic::ArityMismatch { name: SharedCodec::decode(dec)?, expected: SharedCodec::decode(dec)?, got: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            11 => Ok(crate::v1_std_core::CompilerDiagnostic::VariantNotFound { variant: SharedCodec::decode(dec)?, type_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            12 => Ok(crate::v1_std_core::CompilerDiagnostic::FieldNotFound { field: SharedCodec::decode(dec)?, type_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            13 => Ok(crate::v1_std_core::CompilerDiagnostic::MethodNotFound { method: SharedCodec::decode(dec)?, receiver_type: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            14 => Ok(crate::v1_std_core::CompilerDiagnostic::MethodExistenceUndecided { method: SharedCodec::decode(dec)?, receiver_type: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            15 => Ok(crate::v1_std_core::CompilerDiagnostic::MethodExistenceFrontierAdmitted { method: SharedCodec::decode(dec)?, receiver_type: SharedCodec::decode(dec)?, trigger: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            16 => Ok(crate::v1_std_core::CompilerDiagnostic::ReceiverTypeUnestablished { method: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            17 => Ok(crate::v1_std_core::CompilerDiagnostic::TextRepresentationUnidentifiedAtBoundary { position: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            18 => Ok(crate::v1_std_core::CompilerDiagnostic::TextCrossingHasNoImplicitRoute { expected: SharedCodec::decode(dec)?, got: SharedCodec::decode(dec)?, route: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            19 => Ok(crate::v1_std_core::CompilerDiagnostic::GeneratedProviderUnavailable { declaration: SharedCodec::decode(dec)?, cause: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            20 => Ok(crate::v1_std_core::CompilerDiagnostic::AlgebraApplicationEvidenceUnavailable { receiver_type: SharedCodec::decode(dec)?, argument_index: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            21 => Ok(crate::v1_std_core::CompilerDiagnostic::FrontierOccurrenceBudgetExceeded { method: SharedCodec::decode(dec)?, receiver_type: SharedCodec::decode(dec)?, declared: SharedCodec::decode(dec)?, observed: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            22 => Ok(crate::v1_std_core::CompilerDiagnostic::TestCodeReferenced { referrer: SharedCodec::decode(dec)?, target: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            23 => Ok(crate::v1_std_core::CompilerDiagnostic::MissingField { field: SharedCodec::decode(dec)?, type_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            24 => Ok(crate::v1_std_core::CompilerDiagnostic::SiblingOperandEffectOrderUndetermined { construct: SharedCodec::decode(dec)?, first_operand: SharedCodec::decode(dec)?, second_operand: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            25 => Ok(crate::v1_std_core::CompilerDiagnostic::PresentArmScrutineeTypeUnresolved { pattern: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            26 => Ok(crate::v1_std_core::CompilerDiagnostic::NonExhaustiveMatch { missing: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            27 => Ok(crate::v1_std_core::CompilerDiagnostic::CircularDependency { modules: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            28 => Ok(crate::v1_std_core::CompilerDiagnostic::DuplicateModule { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            29 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeAliasCycle { members: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            30 => Ok(crate::v1_std_core::CompilerDiagnostic::DuplicateDeclaration { module_name: SharedCodec::decode(dec)?, name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            31 => Ok(crate::v1_std_core::CompilerDiagnostic::MissingAnnotation { fn_name: SharedCodec::decode(dec)?, what: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            32 => Ok(crate::v1_std_core::CompilerDiagnostic::ParseError { message: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            33 => Ok(crate::v1_std_core::CompilerDiagnostic::InternalError { message: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            34 => Ok(crate::v1_std_core::CompilerDiagnostic::ComplexityUnknown { func_name: SharedCodec::decode(dec)?, reason: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            35 => Ok(crate::v1_std_core::CompilerDiagnostic::WhereRefinementUnenforced { predicate: SharedCodec::decode(dec)?, formal_type: SharedCodec::decode(dec)?, reason: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            36 => Ok(crate::v1_std_core::CompilerDiagnostic::VariantCollision { variant: SharedCodec::decode(dec)?, enum1: SharedCodec::decode(dec)?, enum2: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            37 => Ok(crate::v1_std_core::CompilerDiagnostic::SoleConstructorViolation { type_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            38 => Ok(crate::v1_std_core::CompilerDiagnostic::KernelMintShapeMismatch { declaration_name: SharedCodec::decode(dec)?, cause: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            39 => Ok(crate::v1_std_core::CompilerDiagnostic::OptionalCastNotEliminated { source_type: SharedCodec::decode(dec)?, target_type: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            40 => Ok(crate::v1_std_core::CompilerDiagnostic::BareNoneNotAdmittedByFieldType { field: SharedCodec::decode(dec)?, type_name: SharedCodec::decode(dec)?, declared_type: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            41 => Ok(crate::v1_std_core::CompilerDiagnostic::ConstructorCallAdmissionRefused { constructor_module_path: SharedCodec::decode(dec)?, constructor_decl_name: SharedCodec::decode(dec)?, caller_module_path: SharedCodec::decode(dec)?, caller_decl_name: SharedCodec::decode(dec)?, permitted_callers: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            42 => Ok(crate::v1_std_core::CompilerDiagnostic::AdmitCallersEntryNotDeclRef { constructor_decl_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            43 => Ok(crate::v1_std_core::CompilerDiagnostic::DeclaredTypeNotInhabited { position: SharedCodec::decode(dec)?, expected: SharedCodec::decode(dec)?, got: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            44 => Ok(crate::v1_std_core::CompilerDiagnostic::DeclaredTypeInhabitanceUndecided { position: SharedCodec::decode(dec)?, reason: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            45 => Ok(crate::v1_std_core::CompilerDiagnostic::DeclaredTypeInhabitanceUnmodeled { position: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            46 => Ok(crate::v1_std_core::CompilerDiagnostic::ArithmeticWithoutCarrier { operation: SharedCodec::decode(dec)?, operands: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            47 => Ok(crate::v1_std_core::CompilerDiagnostic::ArithmeticAmbiguousCarrier { operation: SharedCodec::decode(dec)?, candidates: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            48 => Ok(crate::v1_std_core::CompilerDiagnostic::ArithmeticUndecidedCarrier { operation: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            49 => Ok(crate::v1_std_core::CompilerDiagnostic::UnlistedImportUse { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            50 => Ok(crate::v1_std_core::CompilerDiagnostic::ReferenceDerivedImportProviderUnknown { name: SharedCodec::decode(dec)?, referencing_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            51 => Ok(crate::v1_std_core::CompilerDiagnostic::ReferenceDerivedImportExportUnproven { name: SharedCodec::decode(dec)?, referencing_module: SharedCodec::decode(dec)?, provider_module: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            52 => Ok(crate::v1_std_core::CompilerDiagnostic::UnlistedVariantValueUse { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            53 => Ok(crate::v1_std_core::CompilerDiagnostic::AmbiguousReference { name: SharedCodec::decode(dec)?, candidates: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            54 => Ok(crate::v1_std_core::CompilerDiagnostic::AmbiguousAnonymousRecordLiteral { candidates: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            55 => Ok(crate::v1_std_core::CompilerDiagnostic::EffectfulSelfRecursionUnrealized { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            56 => Ok(crate::v1_std_core::CompilerDiagnostic::ModuleFilenameCollision { filename: SharedCodec::decode(dec)?, modules: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            57 => Ok(crate::v1_std_core::CompilerDiagnostic::EmittedSymbolCollision { symbol: SharedCodec::decode(dec)?, identities: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            58 => Ok(crate::v1_std_core::CompilerDiagnostic::NativeEffectRealizationRefused { entry: SharedCodec::decode(dec)?, refusals: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            59 => Ok(crate::v1_std_core::CompilerDiagnostic::NativeIngressProgramRefused { program: SharedCodec::decode(dec)?, reasons: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            60 => Ok(crate::v1_std_core::CompilerDiagnostic::EffectSummaryIncompleteAtFunctionValue { caller: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            61 => Ok(crate::v1_std_core::CompilerDiagnostic::EffectSummaryIncompleteAtLocalBinding { caller: SharedCodec::decode(dec)?, name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            62 => Ok(crate::v1_std_core::CompilerDiagnostic::CallArgumentNameUnknown { callee: SharedCodec::decode(dec)?, argument: SharedCodec::decode(dec)?, declared: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            63 => Ok(crate::v1_std_core::CompilerDiagnostic::CallPositionalSurplus { callee: SharedCodec::decode(dec)?, supplied: SharedCodec::decode(dec)?, capacity: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            64 => Ok(crate::v1_std_core::CompilerDiagnostic::CallArgumentDuplicate { callee: SharedCodec::decode(dec)?, argument: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            65 => Ok(crate::v1_std_core::CompilerDiagnostic::CallPositionalDeficit { callee: SharedCodec::decode(dec)?, parameter: SharedCodec::decode(dec)?, supplied: SharedCodec::decode(dec)?, required: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            66 => Ok(crate::v1_std_core::CompilerDiagnostic::CallNamedArgOnFunctionValue { callee: SharedCodec::decode(dec)?, argument: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            67 => Ok(crate::v1_std_core::CompilerDiagnostic::EqualityOnFunctionMember { type_name: SharedCodec::decode(dec)?, member: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            68 => Ok(crate::v1_std_core::CompilerDiagnostic::EqualityMemberUnjudgeable { type_name: SharedCodec::decode(dec)?, member: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            69 => Ok(crate::v1_std_core::CompilerDiagnostic::EqualityOnInadmissibleType { type_name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            70 => Ok(crate::v1_std_core::CompilerDiagnostic::EqualityOptionalityMismatch { optional_side: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            71 => Ok(crate::v1_std_core::CompilerDiagnostic::EqualityInstantiationBlindGenericSite { operand_type: SharedCodec::decode(dec)?, declaration: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            72 => Ok(crate::v1_std_core::CompilerDiagnostic::CollectionKeyReachesEqualityRoute { key_type: SharedCodec::decode(dec)?, declaration: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            73 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeArgumentArityMismatch { type_name: SharedCodec::decode(dec)?, supplied: SharedCodec::decode(dec)?, declared: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            74 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeArgumentKindMismatch { type_name: SharedCodec::decode(dec)?, param_name: SharedCodec::decode(dec)?, kind_name: SharedCodec::decode(dec)?, supplied: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            75 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeParameterInValuePosition { name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            76 => Ok(crate::v1_std_core::CompilerDiagnostic::OccurrenceTransportViolation { refusal: SharedCodec::decode(dec)? }),
            77 => Ok(crate::v1_std_core::CompilerDiagnostic::ContainerSpellingUnrecognized { name: SharedCodec::decode(dec)?, container_leaf: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            78 => Ok(crate::v1_std_core::CompilerDiagnostic::ServiceConfigReferenceJudgmentDeferred { field: SharedCodec::decode(dec)?, referenced_name: SharedCodec::decode(dec)?, trigger: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            79 => Ok(crate::v1_std_core::CompilerDiagnostic::TransportEmissionNotModeled { transport_kind: SharedCodec::decode(dec)?, service: SharedCodec::decode(dec)?, operation: SharedCodec::decode(dec)?, declaring_module: SharedCodec::decode(dec)?, target: SharedCodec::decode(dec)?, missing_realization_fact: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            80 => Ok(crate::v1_std_core::CompilerDiagnostic::CastRealizationRefused { target: SharedCodec::decode(dec)?, missing_realization_fact: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            81 => Ok(crate::v1_std_core::CompilerDiagnostic::RefinementCastRefused { source: SharedCodec::decode(dec)?, target: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            82 => Ok(crate::v1_std_core::CompilerDiagnostic::TypeNameCarriesNoRecordConstructor { type_name: SharedCodec::decode(dec)?, declared_variants: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            83 => Ok(crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationGap { reader: SharedCodec::decode(dec)?, target_module: SharedCodec::decode(dec)?, name: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            84 => Ok(crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationProfile { grain: SharedCodec::decode(dec)?, modules: SharedCodec::decode(dec)?, modules_realized: SharedCodec::decode(dec)?, declarations: SharedCodec::decode(dec)?, declarations_realized: SharedCodec::decode(dec)?, gaps: SharedCodec::decode(dec)?, summary: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "CompilerDiagnostic" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::Connective
impl SharedCodec for crate::v1_std_core::Connective {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::Connective::Conj => { enc.byte(0); }
            crate::v1_std_core::Connective::Disj => { enc.byte(1); }
            crate::v1_std_core::Connective::NoConnective => { enc.byte(2); }
            crate::v1_std_core::Connective::Arrow => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "Connective")? {
            0 => Ok(crate::v1_std_core::Connective::Conj),
            1 => Ok(crate::v1_std_core::Connective::Disj),
            2 => Ok(crate::v1_std_core::Connective::NoConnective),
            3 => Ok(crate::v1_std_core::Connective::Arrow),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "Connective" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::DeclarationMarker
impl SharedCodec for crate::v1_std_core::DeclarationMarker {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::DeclarationMarker::Unmarked => { enc.byte(0); }
            crate::v1_std_core::DeclarationMarker::TestMarked => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "DeclarationMarker")? {
            0 => Ok(crate::v1_std_core::DeclarationMarker::Unmarked),
            1 => Ok(crate::v1_std_core::DeclarationMarker::TestMarked),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "DeclarationMarker" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::DeclaredCallableIdentity
impl SharedCodec for crate::v1_std_core::DeclaredCallableIdentity {
    fn encode(&self, enc: &mut Encoder) {
        self.owner_module_path.encode(enc);
        self.decl_name.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::DeclaredCallableIdentity { owner_module_path: SharedCodec::decode(dec)?, decl_name: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ErrorNode
impl SharedCodec for crate::v1_std_core::ErrorNode {
    fn encode(&self, enc: &mut Encoder) {
        self.diagnostic.encode(enc);
        self.module_name.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::ErrorNode { diagnostic: SharedCodec::decode(dec)?, module_name: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ExprData
impl SharedCodec for crate::v1_std_core::ExprData {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::ExprData::NoExprData => { enc.byte(0); }
            crate::v1_std_core::ExprData::ExprLiteral { value } => { enc.byte(1); value.encode(enc); }
            crate::v1_std_core::ExprData::ExprElaboratedLiteral { value, elaboration } => { enc.byte(2); value.encode(enc); elaboration.encode(enc); }
            crate::v1_std_core::ExprData::ExprError { kind, message } => { enc.byte(3); kind.encode(enc); message.encode(enc); }
            crate::v1_std_core::ExprData::ExprVar { binding_kind } => { enc.byte(4); binding_kind.encode(enc); }
            crate::v1_std_core::ExprData::ExprFieldAccess { summary } => { enc.byte(5); summary.encode(enc); }
            crate::v1_std_core::ExprData::ExprCall { call_semantics, descent_evidence } => { enc.byte(6); call_semantics.encode(enc); descent_evidence.encode(enc); }
            crate::v1_std_core::ExprData::ExprMethodCall { method_semantics } => { enc.byte(7); method_semantics.encode(enc); }
            crate::v1_std_core::ExprData::ExprMatch => { enc.byte(8); }
            crate::v1_std_core::ExprData::ExprIf => { enc.byte(9); }
            crate::v1_std_core::ExprData::ExprLet => { enc.byte(10); }
            crate::v1_std_core::ExprData::ExprRecordLit { parent_enum } => { enc.byte(11); parent_enum.encode(enc); }
            crate::v1_std_core::ExprData::ExprListLit => { enc.byte(12); }
            crate::v1_std_core::ExprData::ExprBinOp { op, algebra_field, operand } => { enc.byte(13); op.encode(enc); algebra_field.encode(enc); operand.encode(enc); }
            crate::v1_std_core::ExprData::ExprUnaryOp { op } => { enc.byte(14); op.encode(enc); }
            crate::v1_std_core::ExprData::ExprLambda => { enc.byte(15); }
            crate::v1_std_core::ExprData::ExprStringInterp => { enc.byte(16); }
            crate::v1_std_core::ExprData::ExprBlock => { enc.byte(17); }
            crate::v1_std_core::ExprData::ExprCast => { enc.byte(18); }
            crate::v1_std_core::ExprData::ExprForEach => { enc.byte(19); }
            crate::v1_std_core::ExprData::ExprIndex => { enc.byte(20); }
            crate::v1_std_core::ExprData::ExprSlice => { enc.byte(21); }
            crate::v1_std_core::ExprData::ExprReturn => { enc.byte(22); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(23, "ExprData")? {
            0 => Ok(crate::v1_std_core::ExprData::NoExprData),
            1 => Ok(crate::v1_std_core::ExprData::ExprLiteral { value: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::ExprData::ExprElaboratedLiteral { value: SharedCodec::decode(dec)?, elaboration: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::ExprData::ExprError { kind: SharedCodec::decode(dec)?, message: SharedCodec::decode(dec)? }),
            4 => Ok(crate::v1_std_core::ExprData::ExprVar { binding_kind: SharedCodec::decode(dec)? }),
            5 => Ok(crate::v1_std_core::ExprData::ExprFieldAccess { summary: SharedCodec::decode(dec)? }),
            6 => Ok(crate::v1_std_core::ExprData::ExprCall { call_semantics: SharedCodec::decode(dec)?, descent_evidence: SharedCodec::decode(dec)? }),
            7 => Ok(crate::v1_std_core::ExprData::ExprMethodCall { method_semantics: SharedCodec::decode(dec)? }),
            8 => Ok(crate::v1_std_core::ExprData::ExprMatch),
            9 => Ok(crate::v1_std_core::ExprData::ExprIf),
            10 => Ok(crate::v1_std_core::ExprData::ExprLet),
            11 => Ok(crate::v1_std_core::ExprData::ExprRecordLit { parent_enum: SharedCodec::decode(dec)? }),
            12 => Ok(crate::v1_std_core::ExprData::ExprListLit),
            13 => Ok(crate::v1_std_core::ExprData::ExprBinOp { op: SharedCodec::decode(dec)?, algebra_field: SharedCodec::decode(dec)?, operand: SharedCodec::decode(dec)? }),
            14 => Ok(crate::v1_std_core::ExprData::ExprUnaryOp { op: SharedCodec::decode(dec)? }),
            15 => Ok(crate::v1_std_core::ExprData::ExprLambda),
            16 => Ok(crate::v1_std_core::ExprData::ExprStringInterp),
            17 => Ok(crate::v1_std_core::ExprData::ExprBlock),
            18 => Ok(crate::v1_std_core::ExprData::ExprCast),
            19 => Ok(crate::v1_std_core::ExprData::ExprForEach),
            20 => Ok(crate::v1_std_core::ExprData::ExprIndex),
            21 => Ok(crate::v1_std_core::ExprData::ExprSlice),
            22 => Ok(crate::v1_std_core::ExprData::ExprReturn),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ExprData" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ExprErrorKind
impl SharedCodec for crate::v1_std_core::ExprErrorKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::ExprErrorKind::ParseRecoveryError => { enc.byte(0); }
            crate::v1_std_core::ExprErrorKind::SemanticExprError => { enc.byte(1); }
            crate::v1_std_core::ExprErrorKind::InternalExprError => { enc.byte(2); }
            crate::v1_std_core::ExprErrorKind::CensusHeadsBodyStripped => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "ExprErrorKind")? {
            0 => Ok(crate::v1_std_core::ExprErrorKind::ParseRecoveryError),
            1 => Ok(crate::v1_std_core::ExprErrorKind::SemanticExprError),
            2 => Ok(crate::v1_std_core::ExprErrorKind::InternalExprError),
            3 => Ok(crate::v1_std_core::ExprErrorKind::CensusHeadsBodyStripped),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ExprErrorKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::FieldAccessStyle
impl SharedCodec for crate::v1_std_core::FieldAccessStyle {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::FieldAccessStyle::StoredField => { enc.byte(0); }
            crate::v1_std_core::FieldAccessStyle::EnumAccessor => { enc.byte(1); }
            crate::v1_std_core::FieldAccessStyle::OptionalUnwrap => { enc.byte(2); }
            crate::v1_std_core::FieldAccessStyle::TupleFirst => { enc.byte(3); }
            crate::v1_std_core::FieldAccessStyle::TupleSecond => { enc.byte(4); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(5, "FieldAccessStyle")? {
            0 => Ok(crate::v1_std_core::FieldAccessStyle::StoredField),
            1 => Ok(crate::v1_std_core::FieldAccessStyle::EnumAccessor),
            2 => Ok(crate::v1_std_core::FieldAccessStyle::OptionalUnwrap),
            3 => Ok(crate::v1_std_core::FieldAccessStyle::TupleFirst),
            4 => Ok(crate::v1_std_core::FieldAccessStyle::TupleSecond),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "FieldAccessStyle" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::FieldSummary
impl SharedCodec for crate::v1_std_core::FieldSummary {
    fn encode(&self, enc: &mut Encoder) {
        self.access_style.encode(enc);
        self.value_shape.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::FieldSummary { access_style: SharedCodec::decode(dec)?, value_shape: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::FieldValueShape
impl SharedCodec for crate::v1_std_core::FieldValueShape {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::FieldValueShape::PlainValue => { enc.byte(0); }
            crate::v1_std_core::FieldValueShape::OptionalValue => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "FieldValueShape")? {
            0 => Ok(crate::v1_std_core::FieldValueShape::PlainValue),
            1 => Ok(crate::v1_std_core::FieldValueShape::OptionalValue),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "FieldValueShape" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::InferredNode
impl SharedCodec for crate::v1_std_core::InferredNode {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::InferredNode::Resolved { node } => { enc.byte(0); node.encode(enc); }
            crate::v1_std_core::InferredNode::CompilerError { message, span } => { enc.byte(1); message.encode(enc); span.encode(enc); }
            crate::v1_std_core::InferredNode::TypeVariable { id } => { enc.byte(2); id.encode(enc); }
            crate::v1_std_core::InferredNode::Divergent => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "InferredNode")? {
            0 => Ok(crate::v1_std_core::InferredNode::Resolved { node: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::InferredNode::CompilerError { message: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::InferredNode::TypeVariable { id: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::InferredNode::Divergent),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "InferredNode" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::InternTable
impl SharedCodec for crate::v1_std_core::InternTable {
    fn encode(&self, enc: &mut Encoder) {
        self.strings.encode(enc);
        self.index.encode(enc);
        self.next_id.encode(enc);
        self.authored_token_ordinals.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::InternTable { strings: SharedCodec::decode(dec)?, index: SharedCodec::decode(dec)?, next_id: SharedCodec::decode(dec)?, authored_token_ordinals: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::LeafOwner
impl SharedCodec for crate::v1_std_core::LeafOwner {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::LeafOwner::SingleOwner { module } => { enc.byte(0); module.encode(enc); }
            crate::v1_std_core::LeafOwner::LeafAmbiguous => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "LeafOwner")? {
            0 => Ok(crate::v1_std_core::LeafOwner::SingleOwner { module: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::LeafOwner::LeafAmbiguous),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "LeafOwner" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::MatchPattern
impl SharedCodec for crate::v1_std_core::MatchPattern {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::MatchPattern::Bind { declaration } => { enc.byte(0); declaration.encode(enc); }
            crate::v1_std_core::MatchPattern::LitPattern { value } => { enc.byte(1); value.encode(enc); }
            crate::v1_std_core::MatchPattern::VariantPattern { name, parent_enum, field_bindings, parent_identity } => { enc.byte(2); name.encode(enc); parent_enum.encode(enc); field_bindings.encode(enc); parent_identity.encode(enc); }
            crate::v1_std_core::MatchPattern::Wildcard => { enc.byte(3); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(4, "MatchPattern")? {
            0 => Ok(crate::v1_std_core::MatchPattern::Bind { declaration: SharedCodec::decode(dec)? }),
            1 => Ok(crate::v1_std_core::MatchPattern::LitPattern { value: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::MatchPattern::VariantPattern { name: SharedCodec::decode(dec)?, parent_enum: SharedCodec::decode(dec)?, field_bindings: SharedCodec::decode(dec)?, parent_identity: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::MatchPattern::Wildcard),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "MatchPattern" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::MethodSemantics
impl SharedCodec for crate::v1_std_core::MethodSemantics {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::MethodSemantics::PlainMethodSemantics => { enc.byte(0); }
            crate::v1_std_core::MethodSemantics::AlgebraMethodSemantics { method_def, fold_accumulator_type, size_effect, cost_shape, algebra_template } => { enc.byte(1); method_def.encode(enc); fold_accumulator_type.encode(enc); size_effect.encode(enc); cost_shape.encode(enc); algebra_template.encode(enc); }
            crate::v1_std_core::MethodSemantics::ServiceMethodSemantics { service_name, op_params } => { enc.byte(2); service_name.encode(enc); op_params.encode(enc); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(3, "MethodSemantics")? {
            0 => Ok(crate::v1_std_core::MethodSemantics::PlainMethodSemantics),
            1 => Ok(crate::v1_std_core::MethodSemantics::AlgebraMethodSemantics { method_def: SharedCodec::decode(dec)?, fold_accumulator_type: SharedCodec::decode(dec)?, size_effect: SharedCodec::decode(dec)?, cost_shape: SharedCodec::decode(dec)?, algebra_template: SharedCodec::decode(dec)? }),
            2 => Ok(crate::v1_std_core::MethodSemantics::ServiceMethodSemantics { service_name: SharedCodec::decode(dec)?, op_params: SharedCodec::decode(dec)? }),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "MethodSemantics" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::NewlineIndex
impl SharedCodec for crate::v1_std_core::NewlineIndex {
    fn encode(&self, enc: &mut Encoder) {
        self.file.encode(enc);
        self.offsets.encode(enc);
        self.char_codes.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::NewlineIndex { file: SharedCodec::decode(dec)?, offsets: SharedCodec::decode(dec)?, char_codes: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::Node
impl SharedCodec for crate::v1_std_core::Node {
    fn encode(&self, enc: &mut Encoder) {
        self.occurrence_identity.encode(enc);
        self.name.encode(enc);
        self.ident.encode(enc);
        self.span.encode(enc);
        self.ident_span.encode(enc);
        self.children.encode(enc);
        self.connective.encode(enc);
        self.params.encode(enc);
        self.inferred.encode(enc);
        self.return_cardinality.encode(enc);
        self.uses.encode(enc);
        self.body.encode(enc);
        self.transport.encode(enc);
        self.properties.encode(enc);
        self.type_annotation.encode(enc);
        self.is_self_recursive.encode(enc);
        self.has_non_tail_self_call.encode(enc);
        self.match_pattern.encode(enc);
        self.module_item_kind.encode(enc);
        self.declaration_marker.encode(enc);
        self.declaration.encode(enc);
        self.expr_data.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::Node { occurrence_identity: SharedCodec::decode(dec)?, name: SharedCodec::decode(dec)?, ident: SharedCodec::decode(dec)?, span: SharedCodec::decode(dec)?, ident_span: SharedCodec::decode(dec)?, children: SharedCodec::decode(dec)?, connective: SharedCodec::decode(dec)?, params: SharedCodec::decode(dec)?, inferred: SharedCodec::decode(dec)?, return_cardinality: SharedCodec::decode(dec)?, uses: SharedCodec::decode(dec)?, body: SharedCodec::decode(dec)?, transport: SharedCodec::decode(dec)?, properties: SharedCodec::decode(dec)?, type_annotation: SharedCodec::decode(dec)?, is_self_recursive: SharedCodec::decode(dec)?, has_non_tail_self_call: SharedCodec::decode(dec)?, match_pattern: SharedCodec::decode(dec)?, module_item_kind: SharedCodec::decode(dec)?, declaration_marker: SharedCodec::decode(dec)?, declaration: SharedCodec::decode(dec)?, expr_data: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ParsedModuleItemKind
impl SharedCodec for crate::v1_std_core::ParsedModuleItemKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemTypeDeclaration => { enc.byte(0); }
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemFunction => { enc.byte(1); }
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue => { enc.byte(2); }
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemService => { enc.byte(3); }
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemResource => { enc.byte(4); }
            crate::v1_std_core::ParsedModuleItemKind::ModuleItemUnrecognized => { enc.byte(5); }
            crate::v1_std_core::ParsedModuleItemKind::NotAModuleItem => { enc.byte(6); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(7, "ParsedModuleItemKind")? {
            0 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemTypeDeclaration),
            1 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemFunction),
            2 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue),
            3 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemService),
            4 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemResource),
            5 => Ok(crate::v1_std_core::ParsedModuleItemKind::ModuleItemUnrecognized),
            6 => Ok(crate::v1_std_core::ParsedModuleItemKind::NotAModuleItem),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "ParsedModuleItemKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ResolvedCallFormal
impl SharedCodec for crate::v1_std_core::ResolvedCallFormal {
    fn encode(&self, enc: &mut Encoder) {
        self.formal_index.encode(enc);
        self.formal.encode(enc);
        self.matched_argument_index.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::ResolvedCallFormal { formal_index: SharedCodec::decode(dec)?, formal: SharedCodec::decode(dec)?, matched_argument_index: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::ResolvedFormal
impl SharedCodec for crate::v1_std_core::ResolvedFormal {
    fn encode(&self, enc: &mut Encoder) {
        self.parameter_identity.encode(enc);
        self.declared_type.encode(enc);
        self.declaration_bound_conformance.encode(enc);
        self.substitution_basis.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(crate::v1_std_core::ResolvedFormal { parameter_identity: SharedCodec::decode(dec)?, declared_type: SharedCodec::decode(dec)?, declaration_bound_conformance: SharedCodec::decode(dec)?, substitution_basis: SharedCodec::decode(dec)? })
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::UnaryOpKind
impl SharedCodec for crate::v1_std_core::UnaryOpKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::UnaryOpKind::Not => { enc.byte(0); }
            crate::v1_std_core::UnaryOpKind::Neg => { enc.byte(1); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(2, "UnaryOpKind")? {
            0 => Ok(crate::v1_std_core::UnaryOpKind::Not),
            1 => Ok(crate::v1_std_core::UnaryOpKind::Neg),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "UnaryOpKind" }),
        }
    }
}

// SHARED-CODEC PROBE impl for v1_std_core::VarBindingKind
impl SharedCodec for crate::v1_std_core::VarBindingKind {
    fn encode(&self, enc: &mut Encoder) {
        match self {
            crate::v1_std_core::VarBindingKind::LocalValueBinding => { enc.byte(0); }
            crate::v1_std_core::VarBindingKind::FunctionValueBinding => { enc.byte(1); }
            crate::v1_std_core::VarBindingKind::VariantValueBinding { parent_enum, parent_identity } => { enc.byte(2); parent_enum.encode(enc); parent_identity.encode(enc); }
            crate::v1_std_core::VarBindingKind::MatchBoundBinding => { enc.byte(3); }
            crate::v1_std_core::VarBindingKind::ServiceValueBinding => { enc.byte(4); }
        }
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        match dec.tag(5, "VarBindingKind")? {
            0 => Ok(crate::v1_std_core::VarBindingKind::LocalValueBinding),
            1 => Ok(crate::v1_std_core::VarBindingKind::FunctionValueBinding),
            2 => Ok(crate::v1_std_core::VarBindingKind::VariantValueBinding { parent_enum: SharedCodec::decode(dec)?, parent_identity: SharedCodec::decode(dec)? }),
            3 => Ok(crate::v1_std_core::VarBindingKind::MatchBoundBinding),
            4 => Ok(crate::v1_std_core::VarBindingKind::ServiceValueBinding),
            t => Err(DecodeError::UnknownTag { at: 0, tag: t, decoding: "VarBindingKind" }),
        }
    }
}

