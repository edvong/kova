use kova::Error;
use kova::dsl::Column;
use kova::types::{Database, Decode, FromRow, IdentifierMeta, Row};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Author {
    pub id: i32,
    pub name: String,
}

#[derive(Deserialize)]
pub struct CommentDto {
    pub id: i32,
    pub content: String,
    pub commenter: Author,
}

#[allow(non_upper_case_globals)]
impl CommentDto {
    pub const commenter: Column<Author, IdentifierMeta> =
        Column::identifier("comment_dto", "commenter");
}

pub struct PostView {
    pub id: i32,
    pub title: String,
    pub content: String,
    pub author: Author,
    pub comments: Vec<CommentDto>,
}

impl<DB, X> FromRow<DB, X> for PostView
    where
        DB: Database,
        DB: Decode<i32, X>,
        DB: Decode<String, X>,
        DB: Decode<Author, X>,
        DB: Decode<Vec<CommentDto>, X> {
    const COLUMN_COUNT: usize = 5;

    fn from_row_at(row: &<DB as Database>::Row<'_>, idx: &mut usize) -> Result<Self, Error> {
        Ok(Self {
            id: Row::<'_, DB>::get_column::<i32, X>(row, idx, "id")?,
            title: Row::<'_, DB>::get_column::<String, X>(row, idx, "title")?,
            content: Row::<'_, DB>::get_column::<String, X>(row, idx, "content")?,
            author: Row::<'_, DB>::get_column::<Author, X>(row, idx, "author")?,
            comments: Row::<'_, DB>::get_column::<Vec<CommentDto>, X>(row, idx, "comments")?,
        })
    }
}

#[allow(non_upper_case_globals)]
impl PostView {
    pub const author: Column<Author, IdentifierMeta> = Column::identifier("post_view", "author");
    pub const comments: Column<Vec<CommentDto>, IdentifierMeta> =
        Column::identifier("post_view", "comments");
}