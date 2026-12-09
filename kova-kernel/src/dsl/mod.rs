mod arg;
mod assignment;
pub(crate) mod clause;
mod column;
mod comparator;
pub mod component;
pub(crate) mod condition;
mod function;
mod identifier;
#[rustfmt::skip]
pub(crate) mod operand;
mod operator;
#[rustfmt::skip]
mod can;
mod math;
mod relation;
pub mod statement;
pub(crate) mod table;

pub mod func {
    pub use crate::dsl::function::{
        Abs, AbsMarker, Aggregate, AggregateBuild, AggregateMarker, Avg, AvgMarker, CanWhen, Case,
        CaseComplete, Coalesce, CoalesceOutput, Concat, ConcatItem, Count, CountMarker, Else,
        FrameBound, FrameType, Function, Init, IntoCaseBranch, IntoPartitionBy, Length,
        LengthMarker, Lower, LowerMarker, Max, MaxMarker, Min, MinMarker, PartitionBy, Quantifier,
        Scalar, ScalarBuild, ScalarMarker, SetDistinct, SetFilter, SetOrderBy, SetWindow,
        StandardFunction, Sum, SumMarker, Then, Trim, TrimMarker, Unset, Upper, UpperMarker, When,
        Wildcard, Window,
    };
}

pub use {
    arg::{ArgAst, ArgDirect, ArgEncode, IntoArg},
    assignment::{Assignment, StandardAssignment},
    can::{
        CanAlias, CanAssignment, CanCompare, CanConflict, CanDistinct, CanFilter, CanGroup,
        CanMath, CanOrder, CanOrderBy, CanString, CanWindow,
    },
    clause::*,
    column::Column,
    comparator::Comparator,
    component::{Component, Ext, Std},
    condition::Condition,
    identifier::{Identifier, IntoIdentifier},
    math::Math,
    operand::{
        AstNode, Close, Compatible, Dynamic, IntoArrayOutput, IntoNullableOutput, IntoOperand,
        JsonType, JsonbType, MathOperator, Open, Operand, Static, TypedNode, UnifyBranch,
    },
    operator::{Operator, StandardOperator},
    relation::IntoRelationList,
    table::Table,
};

pub trait EraseX {
    type Erased;

    fn erase_x(self) -> Self::Erased;
}