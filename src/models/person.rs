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
use crate::models::media::MediaType;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i64)]
pub enum Race {
    #[default]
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

impl From<i64> for Race {

    fn from(value: i64) -> Self {
        match value {
            1 => Self::White,
            2 => Self::Hispanic,
            3 => Self::Asian,
            4 => Self::Black,
            5 => Self::Desi,
            6 => Self::NativeAmerican,
            _ => Self::default(),
        }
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

impl StaticVariantType for Race {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        i64::static_variant_type()
    }
}

impl ToVariant for Race {

    fn to_variant(&self) -> Variant {
        (*self as i64).to_variant()
    }
}

impl FromVariant for Race {

    fn from_variant(variant: &Variant) -> Option<Self> {
        match variant.get::<i64>()? {
            1 => Some(Self::White),
            2 => Some(Self::Hispanic),
            3 => Some(Self::Asian),
            4 => Some(Self::Black),
            5 => Some(Self::Desi),
            6 => Some(Self::NativeAmerican),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(i64)]
pub enum HairColor {
    #[default]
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

impl From<i64> for HairColor {

    fn from(value: i64) -> Self {
        match value {
            1 => Self::Brunette,
            2 => Self::Brown,
            3 => Self::Blonde,
            4 => Self::Ginger,
            5 => Self::Red,
            6 => Self::Gray,
            7 => Self::White,
            8 => Self::Bald,
            9 => Self::Other,
            _ => Self::default(),
        }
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

impl StaticVariantType for HairColor {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        i64::static_variant_type()
    }
}

impl ToVariant for HairColor {

    fn to_variant(&self) -> Variant {
        (*self as i64).to_variant()
    }
}

impl FromVariant for HairColor {

    fn from_variant(variant: &Variant) -> Option<Self> {
        match variant.get::<i64>()? {
            1 => Some(Self::Brunette),
            2 => Some(Self::Brown),
            3 => Some(Self::Blonde),
            4 => Some(Self::Ginger),
            5 => Some(Self::Red),
            6 => Some(Self::Gray),
            7 => Some(Self::White),
            8 => Some(Self::Bald),
            9 => Some(Self::Other),
            _ => None,
        }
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

type PersonVariant = (
    i64,
    String,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<String>,
    Option<Race>,
    Option<HairColor>,
    String,
    String
);

impl StaticVariantType for Person {

    fn static_variant_type() -> Cow<'static, VariantTy> {
        PersonVariant::static_variant_type()
    }
}

impl ToVariant for Person {

    fn to_variant(&self) -> Variant {
        (
            self.id,
            &self.first_name,
            &self.last_name,
            self.age,
            &self.thumbnail,
            &self.notes,
            self.race_id,
            self.hair_color_id,
            &self.created_at,
            &self.updated_at,
        ).to_variant()
    }
}

impl FromVariant for Person {

    fn from_variant(variant: &Variant) -> Option<Self> {
        let (
            id,
            first_name,
            last_name,
            age,
            thumbnail,
            notes,
            race_id,
            hair_color_id,
            created_at,
            updated_at,
        ) = variant.get::<PersonVariant>()?;

        Some(Self {
            id,
            first_name,
            last_name,
            age,
            thumbnail,
            notes,
            race_id,
            hair_color_id,
            created_at,
            updated_at,
        })
    }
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

impl From<&Person> for PersonInput {

    fn from(person: &Person) -> Self {
        Self {
            first_name: person.first_name.clone(),
            last_name: person.last_name.clone(),
            age: person.age,
            thumbnail: person.thumbnail.clone(),
            notes: person.notes.clone(),
            race_id: person.race_id,
            hair_color_id: person.hair_color_id,
        }
    }
}
