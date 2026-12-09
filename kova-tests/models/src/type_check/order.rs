use kova::Error;
use kova::dsl::Column;
use kova::types::{ColumnMeta, Database, Decode, EncodeRef, FromRow, Model, Relation, Row};

#[derive(Default, Clone)]
pub struct Order {
    pub id: i32,
    pub user_id: i32,
    pub amount: f64,
    pub discount: Option<f64>,
    pub is_active: bool,
    pub raw_data: Vec<u8>,
}

impl Relation for Order {
    const NAME: &'static str = "order";
}

impl<DB, X> FromRow<DB, X> for Order
    where
        DB: Database,
        DB: Decode<i32, X>,
        DB: Decode<f64, X>,
        DB: Decode<Option<f64>, X>,
        DB: Decode<bool, X>,
        DB: Decode<Vec<u8>, X> {
    const COLUMN_COUNT: usize = 6;

    fn from_row_at(row: &<DB as Database>::Row<'_>, idx: &mut usize) -> Result<Self, Error> {
        Ok(Self {
            id: Row::<'_, DB>::get_column::<i32, X>(row, idx, "id")?,
            user_id: Row::<'_, DB>::get_column::<i32, X>(row, idx, "user_id")?,
            amount: Row::<'_, DB>::get_column::<f64, X>(row, idx, "amount")?,
            discount: Row::<'_, DB>::get_column::<Option<f64>, X>(row, idx, "discount")?,
            is_active: Row::<'_, DB>::get_column::<bool, X>(row, idx, "is_active")?,
            raw_data: Row::<'_, DB>::get_column::<Vec<u8>, X>(row, idx, "raw_data")?,
        })
    }
}

impl<DB, X> Model<DB, X> for Order
    where
        DB: Database,
        Self: FromRow<DB, X>,
        DB: EncodeRef<i32, X>,
        DB: EncodeRef<f64, X>,
        DB: EncodeRef<Option<f64>, X>,
        DB: EncodeRef<bool, X>,
        DB: EncodeRef<Vec<u8>, X> {
    const COLUMNS_META: &'static [ColumnMeta] = &[
        ColumnMeta::new("order", "id", true),
        ColumnMeta::new("order", "user_id", false),
        ColumnMeta::new("order", "amount", false),
        ColumnMeta::new("order", "discount", false),
        ColumnMeta::new("order", "is_active", false),
        ColumnMeta::new("order", "raw_data", false),
    ];

    fn write_values<'a>(&'a self, out: &mut Vec<<DB as Database>::Value<'a>>) -> Result<(), Error> {
        out.push(<DB as EncodeRef<i32, X>>::encode_ref(&self.user_id)?);
        out.push(<DB as EncodeRef<f64, X>>::encode_ref(&self.amount)?);
        out.push(<DB as EncodeRef<Option<f64>, X>>::encode_ref(&self.discount)?);
        out.push(<DB as EncodeRef<bool, X>>::encode_ref(&self.is_active)?);
        out.push(<DB as EncodeRef<Vec<u8>, X>>::encode_ref(&self.raw_data)?);
        Ok(())
    }
}

#[allow(non_upper_case_globals)]
impl Order {
    pub const id: Column<i32> = Column::new("order", "id", true);
    pub const user_id: Column<i32> = Column::new("order", "user_id", false);
    pub const amount: Column<f64> = Column::new("order", "amount", false);
    pub const discount: Column<Option<f64>> = Column::new("order", "discount", false);
    pub const is_active: Column<bool> = Column::new("order", "is_active", false);
    pub const raw_data: Column<Vec<u8>> = Column::new("order", "raw_data", false);
    pub const created_at: Column<i32> = Column::new("order", "created_at", true);
}