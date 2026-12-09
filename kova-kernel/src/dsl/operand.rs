use crate::dsl::function::Function;
use crate::dsl::statement::SelectStatement;
use crate::types::{Database, Encode, IdentifierMeta, TableMeta};
use crate::{Error, Result};
use std::marker::PhantomData;

pub struct Operand<'a, DB: Database> {
    pub(crate) inner: OperandNode<'a, DB>,
}

#[derive(Copy, Clone)]
pub enum MathOperator {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

pub(crate) enum OperandNode<'a, DB: Database> {
    Value(DB::Value<'a>),
    Column(IdentifierMeta),
    Table(TableMeta),
    Function(Function<'a, DB>),
    Subselect(Box<SelectStatement<'a, DB>>),
    Wildcard,
    Math(MathOperator, Box<Operand<'a, DB>>, Box<Operand<'a, DB>>),
    Error(Box<Error>),
}

impl<'a, DB: Database> Operand<'a, DB> {
    pub fn from_result(r: Result<DB::Value<'a>>) -> Self {
        match r {
            Ok(v) => Self::from_value(v),
            Err(e) => Self::from_error(e),
        }
    }

    pub fn from_value(value: DB::Value<'a>) -> Self {
        Operand { inner: OperandNode::Value(value) }
    }

    pub fn from_column(meta: IdentifierMeta) -> Self {
        Operand { inner: OperandNode::Column(meta) }
    }

    pub fn from_table(meta: TableMeta) -> Self {
        Operand { inner: OperandNode::Table(meta) }
    }

    pub fn from_function(f: Function<'a, DB>) -> Self {
        Operand { inner: OperandNode::Function(f) }
    }

    pub fn from_select(s: SelectStatement<'a, DB>) -> Self {
        Operand { inner: OperandNode::Subselect(Box::new(s)) }
    }

    pub fn from_wildcard() -> Self {
        Operand { inner: OperandNode::Wildcard }
    }

    pub fn from_math(op: MathOperator, left: Self, right: Self) -> Self {
        Operand { inner: OperandNode::Math(op, Box::new(left), Box::new(right)) }
    }

    pub fn from_error(err: Error) -> Self {
        Operand { inner: OperandNode::Error(Box::new(err)) }
    }

    #[inline(always)]
    pub fn column_name(&self) -> Option<&'static str> {
        match &self.inner {
            OperandNode::Column(meta) => Some(meta.name),
            _ => None,
        }
    }

    #[inline(always)]
    pub fn is_composite(&self) -> bool {
        matches!(self.inner, OperandNode::Function(_) | OperandNode::Math(..))
    }
}

pub struct JsonType;
pub struct JsonbType;

// Concrete type marker (handles any Rust type like primitives, Uuid, Url, etc.)
pub struct Static<T: ?Sized>(PhantomData<T>);

// Marker for dynamic/untyped stuff: SRF columns, JSON chains, subqueries
pub struct Dynamic;

// Helper to wrap Static<T> into Static<Vec<T>> (needed by ArrayAgg, etc.)
pub trait IntoArrayOutput {
    type Output;
}

impl<T> IntoArrayOutput for Static<T> {
    type Output = Static<Vec<T>>;
}

impl IntoArrayOutput for Dynamic {
    type Output = Dynamic;
}

pub trait IntoNullableOutput {
    type Output;
}

impl<T> IntoNullableOutput for Static<T> {
    type Output = Static<Option<T>>;
}

impl IntoNullableOutput for Dynamic {
    type Output = Dynamic;
}

pub trait TypedNode {
    type Output;
}

impl<T: TypedNode> TypedNode for Option<T> {
    type Output = T::Output;
}

// High-level: turns AST nodes into Operands directly (keeps raw literals out)
pub trait AstNode<'a, DB: Database, X>: TypedNode {
    fn into_ast_operand(self) -> Operand<'a, DB>;
}

// Marker: for internal AST wrappers only (Node<T>, Select, Any, All, etc.)
pub struct Close;

// Marker: blanket impl for arbitrary Rust values that implement Encode
pub struct Open;

// Low-level: converts to Operand while checking target type compatibility
#[diagnostic::on_unimplemented(
    message = "cannot use `{Self}` as an operand where `{Target}` is expected (under codec `{X}`)",
    label = "invalid or incompatible SQL operand",
    note = "ensure the operand type is compatible with `{Target}` (see `kova::compatible!`) and encodable under codec `{X}` (implement `Encode<{X}>` and register `kova::codec!`)."
)]
pub trait IntoOperand<'a, Target, DB: Database, K, X> {
    fn into_operand(self) -> Operand<'a, DB>;
}

impl<'a, T, Target, DB, X> IntoOperand<'a, Target, DB, Open, X> for T
    where
        DB: Encode<'a, T, X>,
        Static<T>: Compatible<Target, X> {
    #[inline(always)]
    fn into_operand(self) -> Operand<'a, DB> {
        Operand::from_result(DB::encode(self))
    }
}

// ------------------------------------------
// Type compatibility matrix
// ------------------------------------------
#[diagnostic::on_unimplemented(
    message = "SQL type mismatch: `{Self}` is not compatible with `{Target}` (under codec `{X}`)",
    label = "incompatible SQL type",
    note = "if this is a custom cross-type operation, declare `kova::compatible!({X}, SourceType => TargetType)`."
)]
pub trait Compatible<Target, X> {}

// 1. Static -> Static (Identity, References, Box, and Option Reference Penetration)
impl<T, X> Compatible<Static<T>, X> for Static<T> {}
impl<'a, T, X> Compatible<Static<T>, X> for Static<&'a T> {}
impl<'a, 'b, T, X> Compatible<Static<T>, X> for Static<&'b &'a T> {}
impl<T, X> Compatible<Static<T>, X> for Static<Box<T>> {}
impl<'a, T, X> Compatible<Static<T>, X> for Static<&'a Box<T>> {}

impl<T, X> Compatible<Static<Option<T>>, X> for Static<T> {}
impl<'a, T, X> Compatible<Static<Option<T>>, X> for Static<&'a T> {}
impl<'a, 'b, T, X> Compatible<Static<Option<T>>, X> for Static<&'b &'a T> {}
impl<T, X> Compatible<Static<Option<T>>, X> for Static<Box<T>> {}
impl<'a, T, X> Compatible<Static<Option<T>>, X> for Static<&'a Box<T>> {}
impl<'a, T, X> Compatible<Static<Option<T>>, X> for Static<Option<&'a T>> {}
impl<'a, 'b, T, X> Compatible<Static<Option<T>>, X> for Static<&'b Option<&'a T>> {}

impl<'a, T, X> Compatible<Static<&'a T>, X> for Static<T> {}
impl<'a, T, X> Compatible<Static<Option<&'a T>>, X> for Static<T> {}
impl<'a, T, X> Compatible<Static<Option<&'a T>>, X> for Static<Option<T>> {}
impl<T, X> Compatible<Static<Option<T>>, X> for Static<Option<Option<T>>> {}
impl<'a, T, X> Compatible<Static<Option<T>>, X> for Static<Option<Option<&'a T>>> {}

// String & str / char compatibility
impl<'a, X> Compatible<Static<String>, X> for Static<&'a str> {}
impl<'a, 'b, X> Compatible<Static<String>, X> for Static<&'b &'a str> {}
impl<'a, X> Compatible<Static<Option<String>>, X> for Static<&'a str> {}
impl<'a, 'b, X> Compatible<Static<Option<String>>, X> for Static<&'b &'a str> {}
impl<'a, X> Compatible<Static<Option<String>>, X> for Static<Option<&'a str>> {}
impl<'a, 'b, X> Compatible<Static<Option<String>>, X> for Static<&'b Option<&'a str>> {}
impl<X> Compatible<Static<String>, X> for Static<char> {}
impl<'a, X> Compatible<Static<String>, X> for Static<&'a char> {}
impl<X> Compatible<Static<Option<String>>, X> for Static<char> {}
impl<'a, X> Compatible<Static<Option<String>>, X> for Static<&'a char> {}
impl<X> Compatible<Static<Option<String>>, X> for Static<Option<char>> {}

impl<'a, X> Compatible<Static<&'a str>, X> for Static<String> {}
impl<'a, 'b, X> Compatible<Static<&'a str>, X> for Static<&'b String> {}
impl<'a, X> Compatible<Static<Option<&'a str>>, X> for Static<String> {}
impl<'a, X> Compatible<Static<Option<&'a str>>, X> for Static<Option<String>> {}
impl<'a, X> Compatible<Static<Option<String>>, X> for Static<Option<Option<&'a str>>> {}

// Slice & Fixed-Array -> Vec<T> compatibility
impl<'a, T, X> Compatible<Static<Vec<T>>, X> for Static<&'a [T]> {}
impl<'a, 'b, T, X> Compatible<Static<Vec<T>>, X> for Static<&'b &'a [T]> {}
impl<'a, T, X> Compatible<Static<Option<Vec<T>>>, X> for Static<&'a [T]> {}
impl<'a, 'b, T, X> Compatible<Static<Option<Vec<T>>>, X> for Static<&'b &'a [T]> {}
impl<'a, T, X> Compatible<Static<Option<Vec<T>>>, X> for Static<Option<&'a [T]>> {}
impl<'a, 'b, T, X> Compatible<Static<Option<Vec<T>>>, X> for Static<&'b Option<&'a [T]>> {}

impl<T, const N: usize, X> Compatible<Static<Vec<T>>, X> for Static<[T; N]> {}
impl<'a, T, const N: usize, X> Compatible<Static<Vec<T>>, X> for Static<&'a [T; N]> {}
impl<T, const N: usize, X> Compatible<Static<Option<Vec<T>>>, X> for Static<[T; N]> {}
impl<'a, T, const N: usize, X> Compatible<Static<Option<Vec<T>>>, X> for Static<&'a [T; N]> {}
impl<T, const N: usize, X> Compatible<Static<Option<Vec<T>>>, X> for Static<Option<[T; N]>> {}
impl<'a, T, const N: usize, X> Compatible<Static<Option<Vec<T>>>, X> for Static<Option<&'a [T; N]>> {}

// &str Slices / Arrays -> Vec<String> compatibility
impl<'a, X> Compatible<Static<Vec<String>>, X> for Static<Vec<&'a str>> {}
impl<'a, 'b, X> Compatible<Static<Vec<String>>, X> for Static<&'b Vec<&'a str>> {}
impl<'a, 'b, X> Compatible<Static<Vec<String>>, X> for Static<&'b [&'a str]> {}
impl<'a, 'b, 'c, X> Compatible<Static<Vec<String>>, X> for Static<&'c &'b [&'a str]> {}
impl<'a, const N: usize, X> Compatible<Static<Vec<String>>, X> for Static<[&'a str; N]> {}
impl<'a, 'b, const N: usize, X> Compatible<Static<Vec<String>>, X> for Static<&'b [&'a str; N]> {}

impl<'a, X> Compatible<Static<Option<Vec<String>>>, X> for Static<Vec<&'a str>> {}
impl<'a, 'b, X> Compatible<Static<Option<Vec<String>>>, X> for Static<&'b Vec<&'a str>> {}
impl<'a, 'b, X> Compatible<Static<Option<Vec<String>>>, X> for Static<&'b [&'a str]> {}
impl<'a, 'b, 'c, X> Compatible<Static<Option<Vec<String>>>, X> for Static<&'c &'b [&'a str]> {}
impl<'a, const N: usize, X> Compatible<Static<Option<Vec<String>>>, X> for Static<[&'a str; N]> {}
impl<'a, 'b, const N: usize, X> Compatible<Static<Option<Vec<String>>>, X> for Static<&'b [&'a str; N]> {}
impl<'a, X> Compatible<Static<Option<Vec<String>>>, X> for Static<Option<Vec<&'a str>>> {}
impl<'a, 'b, X> Compatible<Static<Option<Vec<String>>>, X> for Static<Option<&'b [&'a str]>> {}
impl<'a, 'b, 'c, X> Compatible<Static<Option<Vec<String>>>, X> for Static<&'c Option<&'b [&'a str]>> {}
impl<'a, const N: usize, X> Compatible<Static<Option<Vec<String>>>, X> for Static<Option<[&'a str; N]>> {}
impl<'a, 'b, const N: usize, X> Compatible<Static<Option<Vec<String>>>, X> for Static<Option<&'b [&'a str; N]>> {}

// JSON / JSONB compatibility
impl<'a, X> Compatible<Static<JsonbType>, X> for Static<&'a str> {}
impl<X> Compatible<Static<JsonbType>, X> for Static<String> {}
impl<'a, X> Compatible<Static<JsonbType>, X> for Static<&'a String> {}
impl<X> Compatible<Static<JsonbType>, X> for Static<i32> {}
impl<X> Compatible<Static<JsonbType>, X> for Static<bool> {}

impl<'a, X> Compatible<Static<JsonType>, X> for Static<&'a str> {}
impl<X> Compatible<Static<JsonType>, X> for Static<String> {}
impl<'a, X> Compatible<Static<JsonType>, X> for Static<&'a String> {}
impl<X> Compatible<Static<JsonType>, X> for Static<i32> {}
impl<X> Compatible<Static<JsonType>, X> for Static<bool> {}

macro_rules! impl_compatible_cast {
    ($from:ty => $($to:ty),+) => {$(
        impl<X> Compatible<Static<$to>, X> for Static<$from> {}
        impl<'a, X> Compatible<Static<$to>, X> for Static<&'a $from> {}
        impl<'a, 'b, X> Compatible<Static<$to>, X> for Static<&'b &'a $from> {}
        impl<X> Compatible<Static<Option<$to>>, X> for Static<$from> {}
        impl<'a, X> Compatible<Static<Option<$to>>, X> for Static<&'a $from> {}
        impl<'a, 'b, X> Compatible<Static<Option<$to>>, X> for Static<&'b &'a $from> {}
        impl<X> Compatible<Static<Option<$to>>, X> for Static<Option<$from>> {}
        impl<'a, X> Compatible<Static<Option<$to>>, X> for Static<&'a Option<$from>> {}
        impl<'a, X> Compatible<Static<Option<$to>>, X> for Static<Option<&'a $from>> {}
        impl<'a, 'b, X> Compatible<Static<Option<$to>>, X> for Static<&'b Option<&'a $from>> {}
    )+};
}

impl_compatible_cast!(i8  => i16, i32, i64, isize, f32, f64);
impl_compatible_cast!(i16 => i32, i64, isize, f32, f64);
impl_compatible_cast!(i32 => i64, f64);
impl_compatible_cast!(u8  => u16, u32, u64, usize, i16, i32, i64, isize, f32, f64);
impl_compatible_cast!(u16 => u32, u64, usize, i32, i64, f32, f64);
impl_compatible_cast!(u32 => u64, usize, i64, f64);
impl_compatible_cast!(f32 => f64);

// 2. Static -> Dynamic
impl<T: ?Sized, X> Compatible<Dynamic, X> for Static<T> {}

// 3. Dynamic -> Static
impl<T: ?Sized, X> Compatible<Static<T>, X> for Dynamic {}

// 4. Dynamic -> Dynamic
impl<X> Compatible<Dynamic, X> for Dynamic {}

// ------------------------------------------
// Bidirectional Branch Type Unification (LUB)
// ------------------------------------------
#[diagnostic::on_unimplemented(
    message = "incompatible `CASE` branch types: cannot unify `{Self}` with `{Rhs}` (under codec `{X}`)",
    label = "branch type conflicts with previous `CASE` branches",
    note = "all `THEN` and `ELSE` branches in a `CASE` expression must share a common compatible SQL type."
)]
pub trait UnifyBranch<Rhs, X> {
    type Output;
}

// 1. Identity (also unifies covariant lifetimes such as `&'a T` and `&'b T`)
impl<T, X> UnifyBranch<Static<T>, X> for Static<T> {
    type Output = Static<T>;
}

// 2. References & Box <-> Owned `T`
impl<'a, T, X> UnifyBranch<Static<T>, X> for Static<&'a T> {
    type Output = Static<T>;
}
impl<'a, T, X> UnifyBranch<Static<&'a T>, X> for Static<T> {
    type Output = Static<T>;
}
impl<'a, 'b, T, X> UnifyBranch<Static<T>, X> for Static<&'b &'a T> {
    type Output = Static<T>;
}
impl<'a, 'b, T, X> UnifyBranch<Static<&'b &'a T>, X> for Static<T> {
    type Output = Static<T>;
}
impl<T, X> UnifyBranch<Static<T>, X> for Static<Box<T>> {
    type Output = Static<T>;
}
impl<T, X> UnifyBranch<Static<Box<T>>, X> for Static<T> {
    type Output = Static<T>;
}
impl<'a, T, X> UnifyBranch<Static<&'a T>, X> for Static<Box<T>> {
    type Output = Static<T>;
}
impl<'a, T, X> UnifyBranch<Static<Box<T>>, X> for Static<&'a T> {
    type Output = Static<T>;
}

// 3. Nullability propagation (`T` / `&T` / `Box<T>` / `Option<&T>` <-> `Option<T>`)
impl<T, X> UnifyBranch<Static<Option<T>>, X> for Static<T> {
    type Output = Static<Option<T>>;
}
impl<T, X> UnifyBranch<Static<T>, X> for Static<Option<T>> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<T>>, X> for Static<&'a T> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<&'a T>, X> for Static<Option<T>> {
    type Output = Static<Option<T>>;
}
impl<'a, 'b, T, X> UnifyBranch<Static<Option<T>>, X> for Static<&'b &'a T> {
    type Output = Static<Option<T>>;
}
impl<'a, 'b, T, X> UnifyBranch<Static<&'b &'a T>, X> for Static<Option<T>> {
    type Output = Static<Option<T>>;
}
impl<T, X> UnifyBranch<Static<Option<T>>, X> for Static<Box<T>> {
    type Output = Static<Option<T>>;
}
impl<T, X> UnifyBranch<Static<Box<T>>, X> for Static<Option<T>> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<T>>, X> for Static<Option<&'a T>> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<&'a T>>, X> for Static<Option<T>> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<T>, X> for Static<Option<&'a T>> {
    type Output = Static<Option<T>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<&'a T>>, X> for Static<T> {
    type Output = Static<Option<T>>;
}

// 4. `String` <-> `&str` / `&&str` / `char`
impl<'a, X> UnifyBranch<Static<String>, X> for Static<&'a str> {
    type Output = Static<String>;
}
impl<'a, X> UnifyBranch<Static<&'a str>, X> for Static<String> {
    type Output = Static<String>;
}
impl<'a, 'b, X> UnifyBranch<Static<String>, X> for Static<&'b &'a str> {
    type Output = Static<String>;
}
impl<'a, 'b, X> UnifyBranch<Static<&'b &'a str>, X> for Static<String> {
    type Output = Static<String>;
}
impl<'a, X> UnifyBranch<Static<Option<String>>, X> for Static<&'a str> {
    type Output = Static<Option<String>>;
}
impl<'a, X> UnifyBranch<Static<&'a str>, X> for Static<Option<String>> {
    type Output = Static<Option<String>>;
}
impl<'a, 'b, X> UnifyBranch<Static<Option<String>>, X> for Static<&'b &'a str> {
    type Output = Static<Option<String>>;
}
impl<'a, 'b, X> UnifyBranch<Static<&'b &'a str>, X> for Static<Option<String>> {
    type Output = Static<Option<String>>;
}
impl<'a, X> UnifyBranch<Static<String>, X> for Static<Option<&'a str>> {
    type Output = Static<Option<String>>;
}
impl<'a, X> UnifyBranch<Static<Option<&'a str>>, X> for Static<String> {
    type Output = Static<Option<String>>;
}
impl<'a, X> UnifyBranch<Static<Option<String>>, X> for Static<Option<&'a str>> {
    type Output = Static<Option<String>>;
}
impl<'a, X> UnifyBranch<Static<Option<&'a str>>, X> for Static<Option<String>> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<String>, X> for Static<char> {
    type Output = Static<String>;
}
impl<X> UnifyBranch<Static<char>, X> for Static<String> {
    type Output = Static<String>;
}
impl<'a, X> UnifyBranch<Static<&'a str>, X> for Static<char> {
    type Output = Static<String>;
}
impl<'a, X> UnifyBranch<Static<char>, X> for Static<&'a str> {
    type Output = Static<String>;
}
impl<X> UnifyBranch<Static<Option<String>>, X> for Static<char> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<char>, X> for Static<Option<String>> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<String>, X> for Static<Option<char>> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<Option<char>>, X> for Static<String> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<Option<String>>, X> for Static<Option<char>> {
    type Output = Static<Option<String>>;
}
impl<X> UnifyBranch<Static<Option<char>>, X> for Static<Option<String>> {
    type Output = Static<Option<String>>;
}

// 5. Slices & Fixed Arrays <-> `Vec<T>` / `Vec<String>`
impl<'a, T, X> UnifyBranch<Static<Vec<T>>, X> for Static<&'a [T]> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, X> UnifyBranch<Static<&'a [T]>, X> for Static<Vec<T>> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<Vec<T>>>, X> for Static<&'a [T]> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, X> UnifyBranch<Static<&'a [T]>, X> for Static<Option<Vec<T>>> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, X> UnifyBranch<Static<Vec<T>>, X> for Static<Option<&'a [T]>> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<&'a [T]>>, X> for Static<Vec<T>> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<Vec<T>>>, X> for Static<Option<&'a [T]>> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, X> UnifyBranch<Static<Option<&'a [T]>>, X> for Static<Option<Vec<T>>> {
    type Output = Static<Option<Vec<T>>>;
}

impl<T, const N: usize, X> UnifyBranch<Static<Vec<T>>, X> for Static<[T; N]> {
    type Output = Static<Vec<T>>;
}
impl<T, const N: usize, X> UnifyBranch<Static<[T; N]>, X> for Static<Vec<T>> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<Vec<T>>, X> for Static<&'a [T; N]> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<&'a [T; N]>, X> for Static<Vec<T>> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<&'a [T]>, X> for Static<[T; N]> {
    type Output = Static<Vec<T>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<[T; N]>, X> for Static<&'a [T]> {
    type Output = Static<Vec<T>>;
}
impl<'a, 'b, T, const N: usize, X> UnifyBranch<Static<&'a [T]>, X> for Static<&'b [T; N]> {
    type Output = Static<Vec<T>>;
}
impl<'a, 'b, T, const N: usize, X> UnifyBranch<Static<&'b [T; N]>, X> for Static<&'a [T]> {
    type Output = Static<Vec<T>>;
}
impl<T, const N: usize, X> UnifyBranch<Static<Option<Vec<T>>>, X> for Static<[T; N]> {
    type Output = Static<Option<Vec<T>>>;
}
impl<T, const N: usize, X> UnifyBranch<Static<[T; N]>, X> for Static<Option<Vec<T>>> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<Option<Vec<T>>>, X> for Static<&'a [T; N]> {
    type Output = Static<Option<Vec<T>>>;
}
impl<'a, T, const N: usize, X> UnifyBranch<Static<&'a [T; N]>, X> for Static<Option<Vec<T>>> {
    type Output = Static<Option<Vec<T>>>;
}

impl<'a, X> UnifyBranch<Static<Vec<String>>, X> for Static<Vec<&'a str>> {
    type Output = Static<Vec<String>>;
}
impl<'a, X> UnifyBranch<Static<Vec<&'a str>>, X> for Static<Vec<String>> {
    type Output = Static<Vec<String>>;
}
impl<'a, 'b, X> UnifyBranch<Static<Vec<String>>, X> for Static<&'b [&'a str]> {
    type Output = Static<Vec<String>>;
}
impl<'a, 'b, X> UnifyBranch<Static<&'b [&'a str]>, X> for Static<Vec<String>> {
    type Output = Static<Vec<String>>;
}
impl<'a, const N: usize, X> UnifyBranch<Static<Vec<String>>, X> for Static<[&'a str; N]> {
    type Output = Static<Vec<String>>;
}
impl<'a, const N: usize, X> UnifyBranch<Static<[&'a str; N]>, X> for Static<Vec<String>> {
    type Output = Static<Vec<String>>;
}
impl<'a, 'b, const N: usize, X> UnifyBranch<Static<Vec<String>>, X> for Static<&'b [&'a str; N]> {
    type Output = Static<Vec<String>>;
}
impl<'a, 'b, const N: usize, X> UnifyBranch<Static<&'b [&'a str; N]>, X> for Static<Vec<String>> {
    type Output = Static<Vec<String>>;
}
impl<'a, X> UnifyBranch<Static<Option<Vec<String>>>, X> for Static<Vec<&'a str>> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, X> UnifyBranch<Static<Vec<&'a str>>, X> for Static<Option<Vec<String>>> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, 'b, X> UnifyBranch<Static<Option<Vec<String>>>, X> for Static<&'b [&'a str]> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, 'b, X> UnifyBranch<Static<&'b [&'a str]>, X> for Static<Option<Vec<String>>> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, const N: usize, X> UnifyBranch<Static<Option<Vec<String>>>, X> for Static<[&'a str; N]> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, const N: usize, X> UnifyBranch<Static<[&'a str; N]>, X> for Static<Option<Vec<String>>> {
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, 'b, const N: usize, X> UnifyBranch<Static<Option<Vec<String>>>, X>
    for Static<&'b [&'a str; N]>
{
    type Output = Static<Option<Vec<String>>>;
}
impl<'a, 'b, const N: usize, X> UnifyBranch<Static<&'b [&'a str; N]>, X>
    for Static<Option<Vec<String>>>
{
    type Output = Static<Option<Vec<String>>>;
}

// 6. Bidirectional Numeric Lossless Widening
macro_rules! impl_unify_cast {
    ($from:ty => $($to:ty),+) => {$(
        impl<X> UnifyBranch<Static<$to>, X> for Static<$from> { type Output = Static<$to>; }
        impl<X> UnifyBranch<Static<$from>, X> for Static<$to> { type Output = Static<$to>; }
        impl<'a, X> UnifyBranch<Static<$to>, X> for Static<&'a $from> { type Output = Static<$to>; }
        impl<'a, X> UnifyBranch<Static<&'a $from>, X> for Static<$to> { type Output = Static<$to>; }
        impl<'a, X> UnifyBranch<Static<&'a $to>, X> for Static<$from> { type Output = Static<$to>; }
        impl<'a, X> UnifyBranch<Static<$from>, X> for Static<&'a $to> { type Output = Static<$to>; }
        impl<'a, 'b, X> UnifyBranch<Static<&'b $to>, X> for Static<&'a $from> { type Output = Static<$to>; }
        impl<'a, 'b, X> UnifyBranch<Static<&'a $from>, X> for Static<&'b $to> { type Output = Static<$to>; }

        impl<X> UnifyBranch<Static<Option<$to>>, X> for Static<$from> { type Output = Static<Option<$to>>; }
        impl<X> UnifyBranch<Static<$from>, X> for Static<Option<$to>> { type Output = Static<Option<$to>>; }
        impl<'a, X> UnifyBranch<Static<Option<$to>>, X> for Static<&'a $from> { type Output = Static<Option<$to>>; }
        impl<'a, X> UnifyBranch<Static<&'a $from>, X> for Static<Option<$to>> { type Output = Static<Option<$to>>; }

        impl<X> UnifyBranch<Static<$to>, X> for Static<Option<$from>> { type Output = Static<Option<$to>>; }
        impl<X> UnifyBranch<Static<Option<$from>>, X> for Static<$to> { type Output = Static<Option<$to>>; }
        impl<'a, X> UnifyBranch<Static<&'a $to>, X> for Static<Option<$from>> { type Output = Static<Option<$to>>; }
        impl<'a, X> UnifyBranch<Static<Option<$from>>, X> for Static<&'a $to> { type Output = Static<Option<$to>>; }

        impl<X> UnifyBranch<Static<Option<$to>>, X> for Static<Option<$from>> { type Output = Static<Option<$to>>; }
        impl<X> UnifyBranch<Static<Option<$from>>, X> for Static<Option<$to>> { type Output = Static<Option<$to>>; }
    )+};
}

impl_unify_cast!(i8  => i16, i32, i64, isize, f32, f64);
impl_unify_cast!(i16 => i32, i64, isize, f32, f64);
impl_unify_cast!(i32 => i64, f64);
impl_unify_cast!(u8  => u16, u32, u64, usize, i16, i32, i64, isize, f32, f64);
impl_unify_cast!(u16 => u32, u64, usize, i32, i64, f32, f64);
impl_unify_cast!(u32 => u64, usize, i64, f64);
impl_unify_cast!(f32 => f64);

// 7. Dynamic convergence
impl<T, X> UnifyBranch<Dynamic, X> for Static<T> {
    type Output = Static<T>;
}
impl<T, X> UnifyBranch<Static<T>, X> for Dynamic {
    type Output = Static<T>;
}
impl<X> UnifyBranch<Dynamic, X> for Dynamic {
    type Output = Dynamic;
}
