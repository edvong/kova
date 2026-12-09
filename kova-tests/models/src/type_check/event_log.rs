use chrono::{DateTime, Utc};
use jiff::Timestamp;
use kova::Result;
use kova::dsl::Column;
use kova::types::{ColumnMeta, Database, Decode, EncodeRef, FromRow, Model, Relation, Row};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use url::Url;
use uuid::Uuid;

#[derive(Clone)]
pub struct EventLog {
    pub id: Uuid,
    pub description: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: Timestamp,
    pub website: Url,
    pub metadata: HashMap<String, String>,
}

impl Relation for EventLog {
    const NAME: &'static str = "event_log";
}

impl<DB, X> FromRow<DB, X> for EventLog
    where
        DB: Database,
        DB: Decode<Uuid, X>,
        DB: Decode<String, X>,
        DB: Decode<DateTime<Utc>, X>,
        DB: Decode<Timestamp, X>,
        DB: Decode<Url, X>,
        DB: Decode<HashMap<String, String>, X> {
    const COLUMN_COUNT: usize = 6;

    fn from_row_at(row: &<DB as Database>::Row<'_>, idx: &mut usize) -> Result<Self> {
        Ok(Self {
            id: Row::<'_, DB>::get_column::<Uuid, X>(row, idx, "id")?,
            description: Row::<'_, DB>::get_column::<String, X>(row, idx, "description")?,
            created_at: Row::<'_, DB>::get_column::<DateTime<Utc>, X>(row, idx, "created_at")?,
            updated_at: Row::<'_, DB>::get_column::<Timestamp, X>(row, idx, "updated_at")?,
            website: Row::<'_, DB>::get_column::<Url, X>(row, idx, "website")?,
            metadata: Row::<'_, DB>::get_column::<HashMap<String, String>, X>(row, idx, "metadata")?,
        })
    }
}

impl<DB, X> Model<DB, X> for EventLog
    where
        DB: Database,
        Self: FromRow<DB, X>,
        DB: EncodeRef<Uuid, X>,
        DB: EncodeRef<String, X>,
        DB: EncodeRef<DateTime<Utc>, X>,
        DB: EncodeRef<Timestamp, X>,
        DB: EncodeRef<Url, X>,
        DB: EncodeRef<HashMap<String, String>, X> {
    const COLUMNS_META: &'static [ColumnMeta] = &[
        ColumnMeta::new("event_log", "id", true),
        ColumnMeta::new("event_log", "description", false),
        ColumnMeta::new("event_log", "created_at", false),
        ColumnMeta::new("event_log", "updated_at", false),
        ColumnMeta::new("event_log", "website", false),
        ColumnMeta::new("event_log", "metadata", false),
    ];

    fn write_values<'a>(&'a self, out: &mut Vec<<DB as Database>::Value<'a>>) -> Result<()> {
        out.push(<DB as EncodeRef<Uuid, X>>::encode_ref(&self.id)?);
        out.push(<DB as EncodeRef<String, X>>::encode_ref(&self.description)?);
        out.push(<DB as EncodeRef<DateTime<Utc>, X>>::encode_ref(&self.created_at)?);
        out.push(<DB as EncodeRef<Timestamp, X>>::encode_ref(&self.updated_at)?);
        out.push(<DB as EncodeRef<Url, X>>::encode_ref(&self.website)?);
        out.push(<DB as EncodeRef<HashMap<String, String>, X>>::encode_ref(&self.metadata)?);
        Ok(())
    }
}

#[allow(non_upper_case_globals)]
impl EventLog {
    pub const id: Column<Uuid> = Column::new("event_log", "id", true);
    pub const description: Column<String> = Column::new("event_log", "description", false);
    pub const created_at: Column<DateTime<Utc>> = Column::new("event_log", "created_at", false);
    pub const updated_at: Column<Timestamp> = Column::new("event_log", "updated_at", false);
    pub const website: Column<Url> = Column::new("event_log", "website", false);
    pub const metadata: Column<HashMap<String, String>> = Column::new("event_log", "metadata", false);

    // Columns for testing custom type Can*<AppCodec> and Option<CustomType> passthroughs
    pub const opt_website: Column<Option<Url>> = Column::new("event_log", "opt_website", false);
    pub const cost: Column<Decimal> = Column::new("event_log", "cost", false);
    pub const opt_cost: Column<Option<Decimal>> = Column::new("event_log", "opt_cost", false);
    pub const payload: Column<AuditPayload> = Column::new("event_log", "payload", false);
    pub const opt_payload: Column<Option<AuditPayload>> = Column::new("event_log", "opt_payload", false);
    pub const labels: Column<TagList> = Column::new("event_log", "labels", false);
    pub const opt_labels: Column<Option<TagList>> = Column::new("event_log", "opt_labels", false);
}

// Custom numeric domain type for testing `CanMath<AppCodec>`
#[derive(Clone, Copy, Default)]
pub struct Decimal(pub i64);

// Custom JSON domain struct for testing `CanPgJsonb<AppCodec>` / `CanSqliteJson<AppCodec>`
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct AuditPayload {
    pub actor: String,
    pub level: i32,
}

// Custom Array domain type for testing `CanPgArray<AppCodec>` (in Postgres)
#[derive(Clone, Default)]
pub struct TagList(pub Vec<String>);