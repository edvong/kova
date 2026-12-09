use crate::dsl::can::CanConflict;
use crate::dsl::function::{Function, StandardFunction};
use crate::dsl::{
    ArgAst, ArgEncode, AstNode, CanAlias, CanCompare, CanGroup, CanMath, CanOrder, CanString,
    Dynamic, EraseX, IntoArg, Operand, Static, TypedNode,
};
use crate::types::{Database, Encode};
use std::marker::PhantomData;

pub type Abs<E> = Scalar<AbsMarker, E>;
pub type Length<E> = Scalar<LengthMarker, E>;
pub type Lower<E> = Scalar<LowerMarker, E>;
pub type Upper<E> = Scalar<UpperMarker, E>;
pub type Trim<E> = Scalar<TrimMarker, E>;

pub struct Scalar<M, E>(pub E, PhantomData<M>);

impl<M, E: Copy> Copy for Scalar<M, E> {}
impl<M, E: Clone> Clone for Scalar<M, E> {
    #[inline(always)]
    fn clone(&self) -> Self {
        Self(self.0.clone(), PhantomData)
    }
}

impl<M, E> Scalar<M, E> {
    #[inline(always)]
    pub const fn new(expr: E) -> Self {
        Self(expr, PhantomData)
    }
}

pub trait ScalarMarker<E> {
    type Output;
}

pub trait ScalarBuild<'a, DB: Database, E, X>: ScalarMarker<E> {
    fn build_function(expr: E) -> Function<'a, DB>;
}

impl<M, E> TypedNode for Scalar<M, E>
    where
        M: ScalarMarker<E> {
    type Output = M::Output;
}

impl<'a, DB: Database, M, E, X> AstNode<'a, DB, X> for Scalar<M, E>
    where
        M: ScalarBuild<'a, DB, E, X> {
    #[inline(always)]
    fn into_ast_operand(self) -> Operand<'a, DB> {
        Operand::from_function(M::build_function(self.0))
    }
}

impl<M, E> CanAlias for Scalar<M, E> {}
impl<M: CanCompare, E> CanCompare for Scalar<M, E> {}
impl<M: CanOrder, E> CanOrder for Scalar<M, E> {}
impl<M: CanGroup, E: CanGroup> CanGroup for Scalar<M, E> {}
impl<M: CanConflict, E: CanConflict> CanConflict for Scalar<M, E> {}

impl<M, E, X> CanMath<X> for Scalar<M, E>
    where
        Self: TypedNode,
        <Self as TypedNode>::Output: CanMath<X> {
}

impl<M, E, X> CanString<X> for Scalar<M, E>
    where
        Self: TypedNode,
        <Self as TypedNode>::Output: CanString<X> {
}

macro_rules! impl_std_scalar {
    ($marker:ident, $variant:ident, $input_bound:ident => $output:ty) => {
        pub struct $marker;

        impl<E: TypedNode> ScalarMarker<E> for $marker {
            type Output = $output;
        }

        impl<'a, DB: Database, E, X> ScalarBuild<'a, DB, E, X> for $marker
            where
                E: AstNode<'a, DB, X>,
                E::Output: $input_bound<X> {
            #[inline(always)]
            fn build_function(expr: E) -> Function<'a, DB> {
                Function::from(StandardFunction::$variant(Box::new(expr.into_ast_operand())))
            }
        }

        impl CanCompare for $marker {}
        impl CanOrder for $marker {}
        impl CanGroup for $marker {}
        impl CanConflict for $marker {}
    };
}

impl_std_scalar!(AbsMarker, Abs, CanMath => E::Output);
impl_std_scalar!(LengthMarker, Length, CanString => Static<i64>);
impl_std_scalar!(LowerMarker, Lower, CanString => Static<String>);
impl_std_scalar!(UpperMarker, Upper, CanString => Static<String>);
impl_std_scalar!(TrimMarker, Trim, CanString => Static<String>);


// ==========================================
// Coalesce (Compile-Time Option<T> -> T Unwrapping)
// ==========================================

#[diagnostic::on_unimplemented(
    message = "`Coalesce` requires a nullable (`Option<T>`) or dynamic expression, found `{Self}`",
    label = "expression is already non-nullable"
)]
pub trait CoalesceOutput {
    type Output;
}

impl<T> CoalesceOutput for Static<Option<T>> {
    type Output = Static<T>;
}

impl CoalesceOutput for Dynamic {
    type Output = Dynamic;
}

pub struct Coalesce<'a, DB: Database, Output, X> {
    op: Operand<'a, DB>,
    _marker: PhantomData<(Output, X)>,
}

impl<'a, DB: Database, Output, X> Coalesce<'a, DB, Output, X> {
    #[inline(always)]
    pub fn new(expr: Operand<'a, DB>, fallback: Operand<'a, DB>) -> Self {
        Self {
            op: Operand::from_function(Function::from(StandardFunction::Coalesce(
                Box::new(expr),
                Box::new(fallback),
            ))),
            _marker: PhantomData,
        }
    }
}

impl<'a, DB: Database, Output, X> TypedNode for Coalesce<'a, DB, Output, X> {
    type Output = Output;
}

impl<'a, DB: Database, Output, X> AstNode<'a, DB, X> for Coalesce<'a, DB, Output, X> {
    #[inline(always)]
    fn into_ast_operand(self) -> Operand<'a, DB> {
        self.op
    }
}

impl<'a, DB: Database, Output, X> CanCompare for Coalesce<'a, DB, Output, X> {}
impl<'a, DB: Database, Output, X> CanAlias for Coalesce<'a, DB, Output, X> {}
impl<'a, DB: Database, Output, X> CanOrder for Coalesce<'a, DB, Output, X> {}
impl<'a, DB: Database, Output, X> CanGroup for Coalesce<'a, DB, Output, X> {}

impl<'a, DB: Database, Output: CanMath<X>, X> CanMath<X> for Coalesce<'a, DB, Output, X> {}
impl<'a, DB: Database, Output: CanString<X>, X> CanString<X> for Coalesce<'a, DB, Output, X> {}


// ==========================================
// Concat (Heterogeneous AST + Literal Tuple Scalar)
// ==========================================

pub struct ConcatItem<'a, DB: Database, X> {
    pub(crate) operand: Operand<'a, DB>,
    _marker: PhantomData<X>,
}

impl<'a, DB: Database, X> ConcatItem<'a, DB, X> {
    #[inline(always)]
    pub fn new(operand: Operand<'a, DB>) -> Self {
        Self { operand, _marker: PhantomData }
    }
}

impl<'a, DB: Database, X> EraseX for ConcatItem<'a, DB, X> {
    type Erased = Operand<'a, DB>;

    #[inline(always)]
    fn erase_x(self) -> Self::Erased {
        self.operand
    }
}

impl<'a, DB: Database, T, X> IntoArg<ConcatItem<'a, DB, X>, ArgAst> for T
    where
        T: AstNode<'a, DB, X>,
        T::Output: CanString<X> {
    #[inline(always)]
    fn into_arg(self) -> ConcatItem<'a, DB, X> {
        ConcatItem::new(self.into_ast_operand())
    }
}

impl<'a, DB: Database, T, X> IntoArg<ConcatItem<'a, DB, X>, ArgEncode> for T
    where
        DB: Encode<'a, T, X>,
        T: CanString<X> {
    #[inline(always)]
    fn into_arg(self) -> ConcatItem<'a, DB, X> {
        ConcatItem::new(Operand::from_result(DB::encode(self)))
    }
}

pub struct Concat<'a, DB: Database, X> {
    op: Operand<'a, DB>,
    _marker: PhantomData<X>,
}

impl<'a, DB: Database, X> Concat<'a, DB, X> {
    #[inline(always)]
    pub fn new(items: Vec<Operand<'a, DB>>) -> Self {
        Self {
            op: Operand::from_function(Function::from(StandardFunction::Concat(items))),
            _marker: PhantomData,
        }
    }
}

impl<'a, DB: Database, X> TypedNode for Concat<'a, DB, X> {
    type Output = Static<String>;
}

impl<'a, DB: Database, X> AstNode<'a, DB, X> for Concat<'a, DB, X> {
    #[inline(always)]
    fn into_ast_operand(self) -> Operand<'a, DB> {
        self.op
    }
}

impl<'a, DB: Database, X> CanCompare for Concat<'a, DB, X> {}
impl<'a, DB: Database, X> CanAlias for Concat<'a, DB, X> {}
impl<'a, DB: Database, X> CanOrder for Concat<'a, DB, X> {}
impl<'a, DB: Database, X> CanGroup for Concat<'a, DB, X> {}
impl<'a, DB: Database, X> CanString<X> for Concat<'a, DB, X> {}