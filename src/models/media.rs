use rusqlite::Row;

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

#[derive(Debug, Clone)]
pub struct MediaData {
    pub media: Media,
    pub people: Vec<Person>,
    pub tags: Vec<Tag>,
    pub categories: Vec<Category>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum MediaType {
    Mp4 = 1,
    Mov = 2,
    Avi = 3,
    Mkv = 4,
    Jpg = 5,
    Jpeg = 6,
    Png = 7,
    Gif = 8,
    Webp = 9,
}

impl MediaType {

    pub const fn value(self) -> i64 {
        self as i64
    }

    pub const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Mov => "mov",
            Self::Avi => "avi",
            Self::Mkv => "mkv",
            Self::Jpg => "jpg",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Webp => "webp",
        }
    }

    pub const fn is_video(self) -> bool {
        matches!(
            self,
            Self::Mp4 | Self::Mov | Self::Avi | Self::Mkv
        )
    }

    pub const fn is_image(self) -> bool {
        !self.is_video()
    }

    pub const fn media_type(self) -> &'static str {
        if self.is_video() {
            "video"
        } else {
            "image"
        }
    }

    pub fn from_extension(extension: &str) -> Option<Self> {
        match extension.trim_start_matches('.')
            .to_ascii_lowercase().as_str()
        {
            "mp4" => Some(Self::Mp4),
            "mov" => Some(Self::Mov),
            "avi" => Some(Self::Avi),
            "mkv" => Some(Self::Mkv),
            "jpg" => Some(Self::Jpg),
            "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            "gif" => Some(Self::Gif),
            "webp" => Some(Self::Webp),
            _ => None,
        }
    }
}

impl FromSql for MediaType {

    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            1 => Ok(Self::Mp4),
            2 => Ok(Self::Mov),
            3 => Ok(Self::Avi),
            4 => Ok(Self::Mkv),
            5 => Ok(Self::Jpg),
            6 => Ok(Self::Jpeg),
            7 => Ok(Self::Png),
            8 => Ok(Self::Gif),
            9 => Ok(Self::Webp),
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
            1 => Some(Self::Mp4),
            2 => Some(Self::Mov),
            3 => Some(Self::Avi),
            4 => Some(Self::Mkv),
            5 => Some(Self::Jpg),
            6 => Some(Self::Jpeg),
            7 => Some(Self::Png),
            8 => Some(Self::Gif),
            9 => Some(Self::Webp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Media {
    pub id: i64,
    pub title: String,
    pub file: String,
    pub media_type_id: Option<MediaType>,
    pub created_at: String,
    pub updated_at: String,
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

type MediaVariant = (
    i64,
    String,
    String,
    Option<MediaType>,
    String,
    String,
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
            &self.file,
            self.media_type_id,
            &self.created_at,
            &self.updated_at,
        ).to_variant()
    }
}

impl FromVariant for Media {

    fn from_variant(variant: &Variant) -> Option<Self> {
        let (
            id,
            title,
            file,
            media_type_id,
            created_at,
            updated_at,
        ) = variant.get::<MediaVariant>()?;

        Some(Self {
            id,
            title,
            file,
            media_type_id,
            created_at,
            updated_at,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct MediaInput {
    pub title: String,
    pub file: String,
    pub media_type_id: Option<MediaType>,
}

impl From<&Media> for MediaInput {

    fn from(media: &Media) -> Self {
        Self {
            title: media.title.clone(),
            file: media.file.clone(),
            media_type_id: media.media_type_id,
        }
    }
}
