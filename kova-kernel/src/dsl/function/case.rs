use crate::dsl::function::{Function, StandardFunction};
use crate::dsl::{
    AstNode, CanAlias, CanCompare, CanGroup, CanMath, CanOrder, CanString, Close, Condition,
    Dynamic, IntoNullableOutput, IntoOperand, Open, Operand, Static, TypedNode, UnifyBranch,
};
use crate::types::{Database, Encode};
use std::marker::PhantomData;

// Initial uninitialized output placeholder (acts as the left identity of `UnifyBranch`)
pub struct Unset;

impl<R, X> UnifyBranch<R, X> for Unset {
    type Output = R;
}

// 4 strict SQL grammar DFA states: `CASE` -> `WHEN cond` -> `THEN val` -> `ELSE val` (`END`)
pub struct Init;
pub struct When;
pub struct Then;
pub struct Else;

// Only `Init` and `Then` states accept `.when(cond)`
pub trait CanWhen {}
impl CanWhen for Init {}
impl CanWhen for Then {}

// Only `Then` and `Else` states form complete, evaluable SQL expressions
#[diagnostic::on_unimplemented(
    message = "incomplete `CASE` expression (currently in `{Self}` state)",
    label = "complete the `CASE` branch with `.when(...).then(...)` before using it as a SQL expression"
)]
pub trait CaseComplete<Out> {
    type Output;
}

impl<Out: IntoNullableOutput> CaseComplete<Out> for Then {
    type Output = Out::Output;
}

impl<Out> CaseComplete<Out> for Else {
    type Output = Out;
}

#[diagnostic::on_unimplemented(
    message = "`{Self}` cannot be used as a `CASE` branch expression or value under codec `{X}`",
    label = "invalid `CASE` branch value"
)]
pub trait IntoCaseBranch<'a, DB: Database, K, X> {
    type Output;
    fn into_case_operand(self) -> Operand<'a, DB>;
}

impl<'a, DB: Database, T, X> IntoCaseBranch<'a, DB, Close, X> for T
    where
        T: TypedNode + IntoOperand<'a, Dynamic, DB, Close, X> {
    type Output = T::Output;

    #[inline(always)]
    fn into_case_operand(self) -> Operand<'a, DB> {
        self.into_operand()
    }
}

impl<'a, DB: Database, T, X> IntoCaseBranch<'a, DB, Open, X> for T
    where
        DB: Encode<'a, T, X> {
    type Output = Static<T>;

    #[inline(always)]
    fn into_case_operand(self) -> Operand<'a, DB> {
        Operand::from_result(DB::encode(self))
    }
}

pub struct Case<'a, DB: Database, Out, S, X> {
    pub(crate) branches: Vec<(Condition<'a, DB, ()>, Operand<'a, DB>)>,
    pub(crate) pending_when: Option<Condition<'a, DB, ()>>,
    pub(crate) else_: Option<Box<Operand<'a, DB>>>,
    _marker: PhantomData<(Out, S, X)>,
}

impl<'a, DB: Database, X> Case<'a, DB, Unset, Init, X> {
    #[inline(always)]
    pub const fn new() -> Self {
        Self {
            branches: Vec::new(),
            pending_when: None,
            else_: None,
            _marker: PhantomData,
        }
    }
}

impl<'a, DB: Database, Out, S, X> Case<'a, DB, Out, S, X> {
    #[inline(always)]
    pub fn push_when(mut self, cond: Condition<'a, DB, ()>) -> Case<'a, DB, Out, When, X> {
        self.pending_when = Some(cond);
        Case {
            branches: self.branches,
            pending_when: self.pending_when,
            else_: self.else_,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn push_then<NewOut>(mut self, then: Operand<'a, DB>) -> Case<'a, DB, NewOut, Then, X> {
        if let Some(cond) = self.pending_when.take() {
            self.branches.push((cond, then));
        }
        Case {
            branches: self.branches,
            pending_when: None,
            else_: self.else_,
            _marker: PhantomData,
        }
    }

    #[inline(always)]
    pub fn set_else<NewOut>(self, fallback: Operand<'a, DB>) -> Case<'a, DB, NewOut, Else, X> {
        Case {
            branches: self.branches,
            pending_when: None,
            else_: Some(Box::new(fallback)),
            _marker: PhantomData,
        }
    }
}

impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> TypedNode for Case<'a, DB, Out, S, X> {
    type Output = S::Output;
}

impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> AstNode<'a, DB, X> for Case<'a, DB, Out, S, X> {
    #[inline(always)]
    fn into_ast_operand(self) -> Operand<'a, DB> {
        Operand::from_function(Function::from(StandardFunction::Case {
            branches: self.branches,
            else_: self.else_,
        }))
    }
}

impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanCompare for Case<'a, DB, Out, S, X> {}
impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanAlias for Case<'a, DB, Out, S, X> {}
impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanOrder for Case<'a, DB, Out, S, X> {}
impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanGroup for Case<'a, DB, Out, S, X> {}
// impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanConflict for Case<'a, DB, Out, S, X> {}

impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanMath<X> for Case<'a, DB, Out, S, X>
    where
        S::Output: CanMath<X> {
}

impl<'a, DB: Database, Out, S: CaseComplete<Out>, X> CanString<X> for Case<'a, DB, Out, S, X>
    where
        S::Output: CanString<X> {
}