use rusqlite::Row;

#[derive(Debug, Clone)]
pub struct Media {
    pub id: i64,
    pub title: String,
    pub file: String,
    pub media_type_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaInput {
    pub title: String,
    pub file: String,
    pub media_type_id: Option<i64>,
}

impl Media {

    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            title: row.get("title")?,
            file: row.get("file")?,
            media_type_id: row.get("media_type_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}