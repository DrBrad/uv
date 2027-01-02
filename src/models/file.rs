use rusqlite::Row;

use gtk4::glib::Variant;
use gtk4::glib::variant::{
    ToVariant, FromVariant, StaticVariantType,
};
use gtk4::glib::VariantTy;
use std::borrow::Cow;
use std::path::{Path, PathBuf};
use rusqlite::types::{
    FromSql, FromSqlError, FromSqlResult,
    ToSql, ToSqlOutput, ValueRef,
};

use std::io::Read;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i64)]
pub enum FileType {
    Mp4 = 1,
    Mov = 2,
    Avi = 3,
    Mkv = 4,
    Jpg = 5,
    Png = 6,
    Gif = 7,
    Webp = 8,
}

impl FileType {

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
            Self::Png => "png",
            Self::Gif => "gif",
            Self::Webp => "webp",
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
            "png" => Some(Self::Png),
            "gif" => Some(Self::Gif),
            "webp" => Some(Self::Webp),
            _ => None,
        }
    }

    pub fn detect_file_type(path: &PathBuf) -> std::io::Result<Option<Self>> {
        let mut file = std::fs::File::open(path)?;

        let mut header = [0u8; 32];
        let size = file.read(&mut header)?;
        let bytes = &header[..size];

        // JPEG / JPG
        if bytes.starts_with(&[0xFF, 0xD8, 0xFF]) {
            return Ok(Some(Self::Jpg));
        }

        // PNG
        if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
            return Ok(Some(Self::Png));
        }

        // GIF
        if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
            return Ok(Some(Self::Gif));
        }

        // WebP
        if bytes.len() >= 12
            && bytes.starts_with(b"RIFF")
            && &bytes[8..12] == b"WEBP"
        {
            return Ok(Some(Self::Webp));
        }

        // AVI
        if bytes.len() >= 12
            && bytes.starts_with(b"RIFF")
            && &bytes[8..12] == b"AVI "
        {
            return Ok(Some(Self::Avi));
        }

        // MKV (EBML)
        if bytes.starts_with(b"\x1A\x45\xDF\xA3") {
            return Ok(Some(Self::Mkv));
        }

        // MP4 / MOV (ISO Base Media File Format)
        if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
            let brand = &bytes[8..12];

            return Ok(match brand {
                b"qt  " => Some(Self::Mov),
                _ => Some(Self::Mp4),
            });
        }

        Ok(None)
    }
}

impl FromSql for FileType {

    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_i64()? {
            1 => Ok(Self::Mp4),
            2 => Ok(Self::Mov),
            3 => Ok(Self::Avi),
            4 => Ok(Self::Mkv),
            5 => Ok(Self::Jpg),
            6 => Ok(Self::Png),
            7 => Ok(Self::Gif),
            8 => Ok(Self::Webp),
            n => Err(FromSqlError::OutOfRange(n)),
        }
    }
}

impl ToSql for FileType {

    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.value()))
    }
}



impl StaticVariantType for FileType {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        i64::static_variant_type()
    }
}

impl ToVariant for FileType {

    fn to_variant(&self) -> Variant {
        (*self as i64).to_variant()
    }
}

impl FromVariant for FileType {

    fn from_variant(variant: &Variant) -> Option<Self> {
        match variant.get::<i64>()? {
            1 => Some(Self::Mp4),
            2 => Some(Self::Mov),
            3 => Some(Self::Avi),
            4 => Some(Self::Mkv),
            5 => Some(Self::Jpg),
            6 => Some(Self::Png),
            7 => Some(Self::Gif),
            8 => Some(Self::Webp),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct File {
    pub id: i64,
    pub name: String,
    pub file: String,
    pub file_type_id: Option<FileType>,
    pub created_at: String,
    pub updated_at: String,
}

impl File {

    pub fn from_row(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get("id")?,
            name: row.get("name")?,
            file: row.get("file")?,
            file_type_id: row.get("file_type_id")?,
            created_at: row.get("created_at")?,
            updated_at: row.get("updated_at")?,
        })
    }
}

type FileVariant = (
    i64,
    String,
    String,
    Option<FileType>,
    String,
    String,
);

impl StaticVariantType for File {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        FileVariant::static_variant_type()
    }
}

impl ToVariant for File {

    fn to_variant(&self) -> Variant {
        (
            self.id,
            &self.name,
            &self.file,
            self.file_type_id,
            &self.created_at,
            &self.updated_at,
        ).to_variant()
    }
}

impl FromVariant for File {

    fn from_variant(variant: &Variant) -> Option<Self> {
        let (
            id,
            name,
            file,
            file_type_id,
            created_at,
            updated_at,
        ) = variant.get::<FileVariant>()?;

        Some(Self {
            id,
            name,
            file,
            file_type_id,
            created_at,
            updated_at,
        })
    }
}

#[derive(Debug, Clone, Default)]
pub struct FileInput {
    pub name: String,
    pub file: String,
    pub file_type_id: Option<FileType>,
}

impl From<File> for FileInput {

    fn from(file: File) -> Self {
        Self {
            name: file.name,
            file: file.file,
            file_type_id: file.file_type_id,
        }
    }
}
