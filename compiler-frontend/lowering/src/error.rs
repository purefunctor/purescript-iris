use std::sync::Arc;

use building_types::Severity;
use files::FileId;
use indexing::{InstanceEquationId, TypeItemId, ValueEquationId, ValueSignatureId};
use smol_str::SmolStr;
use stabilizing::AstId;
use syntax::cst;

use crate::source::{
    BinderId, InstanceSignatureId, LetBindingEquationId, LetBindingSignatureId, RecordPunId,
};

#[derive(Debug, PartialEq, Eq)]
pub enum LoweringError {
    NotInScope(NotInScope),
    ScopeConflict {
        source: ConstructorSource,
        files: Arc<[FileId]>,
    },
    InvalidStringEscape {
        source: StringLiteralSource,
    },
    OverlappingBinderNames {
        name: SmolStr,
        duplicate: BinderNameSource,
        existing: BinderNameSource,
    },
    DuplicateDeclaration {
        name: SmolStr,
        duplicate: DuplicateDeclarationSource,
        existing: DuplicateDeclarationSource,
    },
    OrphanTypeDeclaration {
        name: SmolStr,
        signature: SignatureSource,
    },
    MismatchedEquationArity {
        name: SmolStr,
        equation: EquationSource,
        first: EquationSource,
        expected: u32,
        actual: u32,
    },
    RecursiveSynonym(RecursiveGroup),
    RecursiveKinds(RecursiveGroup),
}

impl LoweringError {
    pub fn severity(&self) -> Severity {
        Severity::Error
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConstructorSource {
    Binder(AstId<cst::BinderConstructor>),
    Expression(AstId<cst::ExpressionConstructor>),
    OperatorTarget(AstId<cst::InfixDeclaration>),
}

#[derive(Debug, PartialEq, Eq)]
pub enum StringLiteralSource {
    Expression(AstId<cst::ExpressionString>),
    Binder(AstId<cst::BinderString>),
    Type(AstId<cst::TypeString>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinderNameSource {
    Binder(BinderId),
    RecordPun(RecordPunId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignatureSource {
    Value(ValueSignatureId),
    LetBinding(LetBindingSignatureId),
    Instance(InstanceSignatureId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EquationSource {
    Value(ValueEquationId),
    LetBinding(LetBindingEquationId),
    Instance(InstanceEquationId),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateDeclarationSource {
    ValueEquation(ValueEquationId),
    LetSignature(LetBindingSignatureId),
    LetEquation(LetBindingEquationId),
    InstanceSignature(InstanceSignatureId),
    InstanceEquation(InstanceEquationId),
}

impl From<EquationSource> for DuplicateDeclarationSource {
    fn from(source: EquationSource) -> DuplicateDeclarationSource {
        match source {
            EquationSource::Value(id) => DuplicateDeclarationSource::ValueEquation(id),
            EquationSource::LetBinding(id) => DuplicateDeclarationSource::LetEquation(id),
            EquationSource::Instance(id) => DuplicateDeclarationSource::InstanceEquation(id),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum NotInScope {
    BinderConstructor { id: AstId<cst::BinderConstructor> },
    ExprConstructor { id: AstId<cst::ExpressionConstructor> },
    ExprVariable { id: AstId<cst::ExpressionVariable> },
    ExprOperatorName { id: AstId<cst::ExpressionOperatorName> },
    ExprRecordPun { id: AstId<cst::RecordPun> },
    TypeClass { id: AstId<cst::InstanceHead> },
    DeriveClass { id: AstId<cst::DeriveClass> },
    TypeConstructor { id: AstId<cst::TypeConstructor> },
    TypeVariable { id: AstId<cst::TypeVariable> },
    TypeOperatorName { id: AstId<cst::TypeOperatorName> },
    DoFn { kind: DoFn, id: AstId<cst::ExpressionDo> },
    AdoFn { kind: AdoFn, id: AstId<cst::ExpressionAdo> },
    NegateFn { id: AstId<cst::ExpressionNegate> },
    TermOperator { id: AstId<cst::TermOperator> },
    TypeOperator { id: AstId<cst::TypeOperator> },
    TermOperatorTarget { id: AstId<cst::InfixDeclaration> },
    TypeOperatorTarget { id: AstId<cst::InfixDeclaration> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum DoFn {
    Bind,
    Discard,
}

#[derive(Debug, PartialEq, Eq)]
pub enum AdoFn {
    Map,
    Apply,
    Pure,
}

#[derive(Debug, PartialEq, Eq)]
pub struct RecursiveGroup {
    pub group: Arc<[TypeItemId]>,
}
