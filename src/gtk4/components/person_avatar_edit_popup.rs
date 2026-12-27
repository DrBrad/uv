use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gtk4::{Builder, Button, DrawingArea, Image, Label, ListBoxRow, Picture, Scale};
use gtk4::gdk::Texture;
use gtk4::gdk_pixbuf::PixbufLoader;
use gtk4::prelude::{ActionableExt, ButtonExt, PixbufLoaderExt, WidgetExt};
use uv_format::FileSystem;
use crate::gtk4::components::inter::avatar_editor::AvatarEditor;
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

        let form_avatar: DrawingArea = builder
            .object("form_avatar")
            .expect("Couldn't find 'form_avatar' in person_avatar_edit_popup.ui");

        let form_zoom: Scale = builder
            .object("form_zoom")
            .expect("Couldn't find 'form_zoom' in person_avatar_edit_popup.ui");

        let loader = PixbufLoader::new();


        let buf = fs::read("/Users/brad/Downloads/old/PXL_20260420_211702813.TS-000.jpg").unwrap();
        loader.write(&buf).unwrap();
        loader.close().unwrap();

        let image = loader.pixbuf().unwrap();

        let editor = AvatarEditor::new(
            &form_avatar,
            &form_zoom,
            image,
        );

        Self {
            root
        }
    }
}
