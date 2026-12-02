use rusqlite::Row;

#[derive(Debug, Clone)]
pub struct Person {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub age: Option<i64>,
    pub thumbnail: Option<String>,
    pub notes: Option<String>,
    pub race_id: Option<i64>,
    pub hair_color_id: Option<i64>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct PersonInput {
    pub first_name: String,
    pub last_name: Option<String>,
    pub age: Option<i64>,
    pub thumbnail: Option<String>,
    pub notes: Option<String>,
    pub race_id: Option<i64>,
    pub hair_color_id: Option<i64>,
}

impl Person {

    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            first_name: row.get("first_name")?,
            last_name: row.get("last_name")?,
            age: row.get("age")?,
            thumbnail: row.get("thumbnail")?,
            notes: row.get("notes")?,
            race_id: row.get("race_id")?,
            hair_color_id: row.get("hair_color_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}
