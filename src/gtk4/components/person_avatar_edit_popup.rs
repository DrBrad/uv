use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ActionableExt, ButtonExt, WidgetExt};
use uv_format::FileSystem;
use crate::models::person::Person;
use crate::storage::database::container_database::ContainerDatabase;

#[derive(Clone)]
pub struct PersonAvatarEditPopup {
    pub root: gtk4::Box,
}

impl PersonAvatarEditPopup {

    pub fn from_person(person: &Person, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_avatar_edit_popup.ui");
        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_avatar_edit_popup.ui");


        Self {
            root
        }
    }
}
