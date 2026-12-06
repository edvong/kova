#![allow(non_snake_case)]

use crate::dsl::node::Node;
use crate::types::Postgres;
use kova_kernel::dsl::{AstNode, Condition, IntoArg, IntoOperand};
use kova_kernel::dsl::func::{Aggregate, CoalesceOutput, ConcatItem, Scalar};
use kova_kernel::dsl::statement::IntoSelectStatement;

pub type Avg<'a, T, X> = Node<kova_kernel::dsl::func::Avg<'a, Postgres, T, X>>;
pub type Count<'a, T, X> = Node<kova_kernel::dsl::func::Count<'a, Postgres, T, X>>;
pub type Max<'a, T, X> = Node<kova_kernel::dsl::func::Max<'a, Postgres, T, X>>;
pub type Min<'a, T, X> = Node<kova_kernel::dsl::func::Min<'a, Postgres, T, X>>;
pub type Sum<'a, T, X> = Node<kova_kernel::dsl::func::Sum<'a, Postgres, T, X>>;

pub type Abs<T> = Node<kova_kernel::dsl::func::Abs<T>>;
pub type Length<T> = Node<kova_kernel::dsl::func::Length<T>>;
pub type Lower<T> = Node<kova_kernel::dsl::func::Lower<T>>;
pub type Upper<T> = Node<kova_kernel::dsl::func::Upper<T>>;
pub type Trim<T> = Node<kova_kernel::dsl::func::Trim<T>>;
pub type Math<'a, O, X> = Node<kova_kernel::dsl::Math<'a, Postgres, O, X>>;
pub type Coalesce<'a, O, X> = Node<kova_kernel::dsl::func::Coalesce<'a, Postgres, O, X>>;
pub type Concat<'a, X> = Node<kova_kernel::dsl::func::Concat<'a, Postgres, X>>;

pub const fn Avg<'a, T, X>(t: T) -> Avg<'a, T, X> {
    Node(Aggregate::new(t))
}

pub const fn Count<'a, T, X>(t: T) -> Count<'a, T, X> {
    Node(Aggregate::new(t))
}

// pub const fn CountAll<'a, X>() -> Count<'a, Wildcard, X> {
//     Count(Wildcard)
// }

pub const fn Max<'a, T, X>(t: T) -> Max<'a, T, X> {
    Node(Aggregate::new(t))
}

pub const fn Min<'a, T, X>(t: T) -> Min<'a, T, X> {
    Node(Aggregate::new(t))
}

pub const fn Sum<'a, T, X>(t: T) -> Sum<'a, T, X> {
    Node(Aggregate::new(t))
}

pub const fn Abs<T>(t: T) -> Abs<T> {
    Node(Scalar::new(t))
}

pub const fn Length<T>(t: T) -> Length<T> {
    Node(Scalar::new(t))
}

pub const fn Lower<T>(t: T) -> Lower<T> {
    Node(Scalar::new(t))
}

pub const fn Upper<T>(t: T) -> Upper<T> {
    Node(Scalar::new(t))
}

// pub(crate) const fn Math<'a>()

pub const fn Trim<T>(t: T) -> Trim<T> {
    Node(Scalar::new(t))
}

#[inline(always)]
pub fn Coalesce<'a, E, V, K, X>(expr: E, fallback: V)
    -> Coalesce<'a, <E::Output as CoalesceOutput>::Output, X>
    where
        E: AstNode<'a, Postgres, X>,
        E::Output: CoalesceOutput,
        V: IntoOperand<'a, <E::Output as CoalesceOutput>::Output, Postgres, K, X> {
    Node(kova_kernel::dsl::func::Coalesce::new(
        expr.into_ast_operand(),
        fallback.into_operand(),
    ))
}

#[inline(always)]
pub fn Exists<'a, V, X>(v: V) -> Condition<'a, Postgres, X>
    where
        V: IntoSelectStatement<'a, Postgres, X> {
    Condition::exists(v)
}

#[inline(always)]
pub fn NotExists<'a, V, X>(v: V) -> Condition<'a, Postgres, X>
    where
        V: IntoSelectStatement<'a, Postgres, X> {
    Condition::not_exists(v)
}

#[inline(always)]
pub fn Concat<'a, A, M, X>(args: A) -> Concat<'a, X>
    where
        A: IntoArg<ConcatItem<'a, Postgres, X>, M> {
    Node(kova_kernel::dsl::func::Concat::new(args.into_args_erased()))
}