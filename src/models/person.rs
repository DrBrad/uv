use rusqlite::{Row, ToSql};
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSqlOutput, ValueRef};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum Race {
    White = 1,
    Hispanic = 2,
    Asian = 3,
    Black = 4,
    Desi = 5,
    NativeAmerican = 6,
}

impl Race {

    pub const fn value(self) -> i64 {
        self as i64
    }
}

impl FromSql for Race {

    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            1 => Ok(Self::White),
            2 => Ok(Self::Hispanic),
            3 => Ok(Self::Asian),
            4 => Ok(Self::Black),
            5 => Ok(Self::Desi),
            6 => Ok(Self::NativeAmerican),
            n => Err(FromSqlError::OutOfRange(n)),
        }
    }
}

impl ToSql for Race {

    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.value()))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum HairColor {
    Brunette = 1,
    Brown = 2,
    Blonde = 3,
    Ginger = 4,
    Red = 5,
    Gray = 6,
    White = 7,
    Bald = 8,
    Other = 9,
}

impl HairColor {

    pub const fn value(self) -> i64 {
        self as i64
    }
}

impl FromSql for HairColor {

    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            1 => Ok(Self::Brunette),
            2 => Ok(Self::Brown),
            3 => Ok(Self::Blonde),
            4 => Ok(Self::Ginger),
            5 => Ok(Self::Red),
            6 => Ok(Self::Gray),
            7 => Ok(Self::White),
            8 => Ok(Self::Bald),
            9 => Ok(Self::Other),
            n => Err(FromSqlError::OutOfRange(n)),
        }
    }
}

impl ToSql for HairColor {


    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.value()))
    }
}

#[derive(Debug, Clone)]
pub struct Person {
    pub id: i64,
    pub first_name: String,
    pub last_name: Option<String>,
    pub age: Option<i64>,
    pub thumbnail: Option<String>,
    pub notes: Option<String>,
    pub race_id: Option<Race>,
    pub hair_color_id: Option<HairColor>,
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
    pub race_id: Option<Race>,
    pub hair_color_id: Option<HairColor>,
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

impl From<Person> for PersonInput {

    fn from(person: Person) -> Self {
        Self {
            first_name: person.first_name,
            last_name: person.last_name,
            age: person.age,
            thumbnail: person.thumbnail,
            notes: person.notes,
            race_id: person.race_id,
            hair_color_id: person.hair_color_id,
        }
    }
}
