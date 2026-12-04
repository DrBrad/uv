use rusqlite::Row;

use rusqlite::types::{
    FromSql, FromSqlError, FromSqlResult,
    ToSql, ToSqlOutput, ValueRef,
};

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

#[derive(Debug, Clone)]
pub struct Media {
    pub id: i64,
    pub title: String,
    pub file: String,
    pub media_type_id: Option<MediaType>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Default)]
pub struct MediaInput {
    pub title: String,
    pub file: String,
    pub media_type_id: Option<MediaType>,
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

impl From<Media> for MediaInput {

    fn from(media: Media) -> Self {
        Self {
            title: media.title,
            file: media.file,
            media_type_id: media.media_type_id,
        }
    }
}
