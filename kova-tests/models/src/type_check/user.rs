#![allow(unreachable_code, dead_code, unused)]

use kova::{Error, Result};
use kova::dsl::{Column, Table};
use kova::types::{ColumnMeta, Database, Decode, EncodeRef, FromRow, Model, Relation, Row};

#[derive(Default, Clone)]
pub struct User {
    pub id: i32,
    pub name: String,
    pub bio: Option<String>,
    pub balance: f64,
    pub is_active: bool,
}

#[allow(non_upper_case_globals)]
pub const User: Table<User> = Table::new("user");

impl Relation for User {
    const NAME: &'static str = "user";
}

impl<DB, X> FromRow<DB, X> for User
    where
        DB: Database,
        DB: Decode<i32, X>,
        DB: Decode<String, X>,
        DB: Decode<Option<String>, X>,
        DB: Decode<f64, X>,
        DB: Decode<bool, X> {
    const COLUMN_COUNT: usize = 5;

    fn from_row_at(row: &<DB as Database>::Row<'_>, idx: &mut usize) -> Result<Self, Error> {
        Ok(Self {
            id: Row::<'_, DB>::get_column::<i32, X>(row, idx, "id")?,
            name: Row::<'_, DB>::get_column::<String, X>(row, idx, "name")?,
            bio: Row::<'_, DB>::get_column::<Option<String>, X>(row, idx, "bio")?,
            balance: Row::<'_, DB>::get_column::<f64, X>(row, idx, "balance")?,
            is_active: Row::<'_, DB>::get_column::<bool, X>(row, idx, "is_active")?,
        })
    }
}

impl<DB, X> Model<DB, X> for User
    where
        DB: Database,
        Self: FromRow<DB, X>,
        DB: EncodeRef<String, X>,
        DB: EncodeRef<Option<String>, X>,
        DB: EncodeRef<f64, X>,
        DB: EncodeRef<bool, X> {
    const COLUMNS_META: &'static [ColumnMeta] = &[
        ColumnMeta::new("user", "id", true),
        ColumnMeta::new("user", "name", false),
        ColumnMeta::new("user", "bio", false),
        ColumnMeta::new("user", "balance", false),
        ColumnMeta::new("user", "is_active", false),
    ];

    fn write_values<'a>(&'a self, out: &mut Vec<<DB as Database>::Value<'a>>) -> Result<()> {
        out.push(<DB as EncodeRef<String, X>>::encode_ref(&self.name)?);
        out.push(<DB as EncodeRef<Option<String>, X>>::encode_ref(&self.bio)?);
        out.push(<DB as EncodeRef<f64, X>>::encode_ref(&self.balance)?);
        out.push(<DB as EncodeRef<bool, X>>::encode_ref(&self.is_active)?);
        Ok(())
    }
}

#[allow(non_upper_case_globals)]
impl User {
    pub const id: Column<i32> = Column::new("user", "id", true);
    pub const name: Column<String> = Column::new("user", "name", false);
    pub const bio: Column<Option<String>> = Column::new("user", "bio", false);
    pub const balance: Column<f64> = Column::new("user", "balance", false);
    pub const is_active: Column<bool> = Column::new("user", "is_active", false);
}