use gtk4::glib::{
    Variant,
    VariantTy,
    variant::{ToVariant, FromVariant, StaticVariantType},
};

use std::borrow::Cow;
use std::ops::Deref;
use uv_format::Header;

#[derive(Debug, Clone)]
pub struct HeaderVariant(pub Header);

impl Deref for HeaderVariant {
    type Target = Header;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl From<Header> for HeaderVariant {
    fn from(header: Header) -> Self {
        Self(header)
    }
}

impl From<HeaderVariant> for Header {
    fn from(header: HeaderVariant) -> Self {
        header.0
    }
}

impl StaticVariantType for HeaderVariant {
    fn static_variant_type() -> Cow<'static, VariantTy> {
        Vec::<u8>::static_variant_type()
    }
}

impl ToVariant for HeaderVariant {
    fn to_variant(&self) -> Variant {
        self.0
            .to_bytes()
            .expect("Invalid filesystem header")
            .to_vec()
            .to_variant()
    }
}

impl FromVariant for HeaderVariant {
    fn from_variant(variant: &Variant) -> Option<Self> {
        let bytes = variant.get::<Vec<u8>>()?;

        Header::from_bytes(&bytes)
            .ok()
            .map(Self)
    }
}
