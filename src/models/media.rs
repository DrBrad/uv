use rusqlite::{params, Connection, Row, OptionalExtension};

use gtk4::glib::Variant;
use gtk4::glib::variant::{
    ToVariant, FromVariant, StaticVariantType,
};
use gtk4::glib::VariantTy;
use std::borrow::Cow;

use rusqlite::types::{
    FromSql, FromSqlError, FromSqlResult,
    ToSql, ToSqlOutput, ValueRef,
};

use crate::models::person::Person;
use crate::models::tag::Tag;
use crate::models::category::Category;
use crate::models::file::File;

#[derive(Debug, Clone)]
pub struct MediaData {
    pub media: Media,
    pub people: Vec<Person>,
    pub tags: Vec<Tag>,
    pub categories: Vec<Category>,
    pub files: Vec<File>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum MediaType {
    Image = 1,
    Video = 2,
    Set = 3,
}

impl MediaType {

    pub const fn value(self) -> i64 {
        self as i64
    }
}

impl FromSql for MediaType {

    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            1 => Ok(Self::Image),
            2 => Ok(Self::Video),
            3 => Ok(Self::Set),
            n => Err(FromSqlError::OutOfRange(n)),
        }
    }
}

impl ToSql for MediaType {

    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.value()))
    }
}



impl StaticVariantType for MediaType {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        i64::static_variant_type()
    }
}

impl ToVariant for MediaType {

    fn to_variant(&self) -> Variant {
        (*self as i64).to_variant()
    }
}

impl FromVariant for MediaType {

    fn from_variant(variant: &Variant) -> Option<Self> {
        match variant.get::<i64>()? {
            1 => Some(Self::Image),
            2 => Some(Self::Video),
            3 => Some(Self::Set),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Media {
    pub id: i64,
    pub title: String,
    pub file_id: Vec<i64>,
    pub media_type_id: Option<MediaType>,
    pub created_at: String,
    pub updated_at: String,
    pub first_file: Option<File>,
}

impl Media {

    pub fn from_row(
        row: &Row<'_>,
        conn: &Connection,
    ) -> rusqlite::Result<Self> {
        let id: i64 = row.get("id")?;

        // Get all associated file IDs.
        let file_id = {
            let mut stmt = conn.prepare_cached(
                "
            SELECT file_id
            FROM Media_Files
            WHERE media_id = ?1
            ORDER BY position ASC
            "
            )?;

            stmt.query_map(params![id], |row| {
                row.get::<_, i64>(0)
            })?.collect::<rusqlite::Result<Vec<i64>>>()?
        };

        // Get the first associated file.
        let first_file = {
            let mut stmt = conn.prepare_cached(
                "
            SELECT f.*
            FROM File f
            INNER JOIN Media_Files mf
                ON mf.file_id = f.id
            WHERE mf.media_id = ?1
            ORDER BY mf.position ASC
            LIMIT 1
            "
            )?;

            stmt.query_row(
                params![id],
                File::from_row,
            ).optional()?
        };

        Ok(Self {
            id,
            title: row.get("title")?,
            file_id,
            media_type_id: row.get("media_type_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
            first_file,
        })
    }
/*
    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            title: row.get("title")?,
            file_id: row.get("file_id")?,
            media_type_id: row.get("media_type_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }*/
}

type MediaVariant = (
    i64,
    String,
    Vec<i64>,
    Option<MediaType>,
    String,
    String,
    Option<File>
);

impl StaticVariantType for Media {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        MediaVariant::static_variant_type()
    }
}

impl ToVariant for Media {

    fn to_variant(&self) -> Variant {
        (
            self.id,
            &self.title,
            &self.file_id,
            self.media_type_id,
            &self.created_at,
            &self.updated_at,
            &self.first_file,
        ).to_variant()
    }
}

impl FromVariant for Media {

    fn from_variant(variant: &Variant) -> Option<Self> {
        let (
            id,
            title,
            file_id,
            media_type_id,
            created_at,
            updated_at,
            first_file,
        ) = variant.get::<MediaVariant>()?;

        Some(Self {
            id,
            title,
            file_id,
            media_type_id,
            created_at,
            updated_at,
            first_file,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct MediaInput {
    pub title: String,
    pub file_id: Vec<i64>,
    pub media_type_id: Option<MediaType>,
}

impl From<Media> for MediaInput {

    fn from(media: Media) -> Self {
        Self {
            title: media.title,
            file_id: media.file_id,
            media_type_id: media.media_type_id,
        }
    }
}
