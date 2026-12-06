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
        Abs, AbsMarker, Aggregate, AggregateBuild, AggregateMarker, Avg, AvgMarker, Coalesce,
        CoalesceOutput, Concat, ConcatItem, Count, CountMarker, FrameBound, FrameType, Function,
        IntoPartitionBy, Length, LengthMarker, Lower, LowerMarker, Max, MaxMarker, Min, MinMarker,
        PartitionBy, Quantifier, Scalar, ScalarBuild, ScalarMarker, SetDistinct, SetFilter,
        SetOrderBy, SetWindow, StandardFunction, Sum, SumMarker, Trim, TrimMarker, Upper,
        UpperMarker, Wildcard, Window,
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
    component::{Component, Std, Ext},
    condition::Condition,
    identifier::{Identifier, IntoIdentifier},
    math::Math,
    operand::{
        AstNode, Close, Compatible, Dynamic, IntoArrayOutput, IntoOperand, JsonType, JsonbType,
        MathOperator, Open, Operand, Static, TypedNode,
    },
    operator::{Operator, StandardOperator},
    relation::IntoRelationList,
    table::Table,
};

pub trait EraseX {
    type Erased;

    fn erase_x(self) -> Self::Erased;
}