use kova::dsl::Column;
use kova::types::{ColumnMeta, Database, FromRow, Model, Relation};

pub struct Post;

impl Relation for Post {
    const NAME: &'static str = "post";
}

impl<DB: Database, X> FromRow<DB, X> for Post {
    const COLUMN_COUNT: usize = 0;

    fn from_row_at(_: &<DB as Database>::Row<'_>, _idx: &mut usize) -> kova::Result<Self> {
        unimplemented!()
    }
}

impl<DB: Database, X> Model<DB, X> for Post {
    const COLUMNS_META: &'static [ColumnMeta] = &[];

    fn write_values<'a>(&'a self, _out: &mut Vec<<DB as Database>::Value<'a>>) -> kova::Result<()> {
        unimplemented!()
    }
}

#[allow(non_upper_case_globals)]
impl Post {
    pub const id: Column<i32> = Column::new("post", "id", false);
    pub const title: Column<String> = Column::new("post", "title", false);
    pub const content: Column<String> = Column::new("post", "content", false);
    pub const author_id: Column<i32> = Column::new("post", "author_id", false);
    pub const tags: Column<Vec<String>> = Column::new("post", "tags", false);
}