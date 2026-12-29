use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gtk4::{style_context_add_provider_for_display, Builder, Button, CssProvider, DrawingArea, Image, Label, ListBoxRow, Picture, Scale, gdk};
use gtk4::gdk::Texture;
use gtk4::gdk_pixbuf::PixbufLoader;
use gtk4::prelude::{ActionableExt, ButtonExt, PixbufLoaderExt, WidgetExt};
use uv_format::FileSystem;
use crate::gtk4::actions::person_avatar_edit_actions::register_person_avatar_edit_actions;
use crate::gtk4::components::inter::avatar_editor::AvatarEditor;
use crate::models::media::Media;
use crate::models::person::Person;
use crate::storage::database::container_database::ContainerDatabase;

#[derive(Clone)]
pub struct MediaTagsEditPopup {
    pub root: gtk4::Box,
}

impl MediaTagsEditPopup {

    pub fn from_media(media: &Media, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_tags_edit_popup.ui");

        //let provider = CssProvider::new();
        //provider.load_from_resource("/com/uv/rust/res/ui/media_tags_edit_popup.css");
        //style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
        
        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in media_tags_edit_popup.ui");

        let _self = Self {
            root,
        };

        //register_person_avatar_edit_actions(&_self, fs, db);

        _self
    }
}
