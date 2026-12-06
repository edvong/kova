use crate::query::exec::{execute_affected, fetch_one, fetch_rows};
use crate::types::{PgExecutor, Postgres};
use kova_kernel::Result;
use kova_kernel::database::Executor;
use kova_kernel::dsl::statement::RawStatement;
use kova_kernel::dsl::{Bind, IntoArg};
use kova_kernel::types::{DecodeColumn, FromRow, Statement as CoreStatement};
use std::borrow::Cow;
use std::iter::once;
use std::marker::PhantomData;

pub struct Statement<'c, 'a, E, X> {
    executor: &'c Executor<E>,
    statement: RawStatement<'a, Postgres>,
    _marker: PhantomData<X>,
}

impl<'c, 'a, E, X> CoreStatement<'c, 'a, E, X> for Statement<'c, 'a, E, X> {
    fn new<S: Into<Cow<'a, str>>>(executor: &'c Executor<E>, sql: S) -> Self {
        Self { executor, statement: RawStatement::new(sql), _marker: PhantomData }
    }
}

impl<'c, 'a, E, X> Statement<'c, 'a, E, X> {
    pub fn bind<A, M>(mut self, args: A) -> Self
        where
            A: IntoArg<Bind<'a, Postgres, X>, M> {
        self.statement.bind(args.into_args_erased());
        self
    }
}

impl<'c, 'a, E, X> Statement<'c, 'a, E, X>
    where
        E: PgExecutor {
    pub async fn execute(self) -> Result<u64> {
        execute_affected(self.executor, once(self.statement.build()?)).await
    }

    pub async fn load_as<U>(self) -> Result<Vec<U>>
        where
            U: FromRow<Postgres, X> {
        fetch_rows(self.executor, once(self.statement.build()?), |row| U::from_row(&row)).await
    }

    pub async fn load_in<U>(self) -> Result<Vec<U>>
        where
            U: DecodeColumn<Postgres, X> {
        fetch_rows(self.executor, once(self.statement.build()?), |row| U::extract(&row)).await
    }

    pub async fn one_as<U>(self) -> Result<Option<U>>
        where
            U: FromRow<Postgres, X> {
        fetch_one(self.executor, once(self.statement.build()?), |row| U::from_row(&row)).await
    }

    pub async fn one_in<U>(self) -> Result<Option<U>>
        where
            U: DecodeColumn<Postgres, X> {
        fetch_one(self.executor, once(self.statement.build()?), |row| U::extract(&row)).await
    }
}
