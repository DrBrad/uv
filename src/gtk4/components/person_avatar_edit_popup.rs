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
use crate::models::person::Person;
use crate::storage::database::container_database::ContainerDatabase;

#[derive(Clone)]
pub struct PersonAvatarEditPopup {
    pub root: gtk4::Box,
    pub form_submit: Button,
    pub editor: AvatarEditor,
}

impl PersonAvatarEditPopup {

    pub fn from_person(person: &Person, avatar_path: &str, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_avatar_edit_popup.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/form.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);
        
        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_avatar_edit_popup.ui");

        let form_avatar: DrawingArea = builder
            .object("form_avatar")
            .expect("Couldn't find 'form_avatar' in person_avatar_edit_popup.ui");

        let form_zoom: Scale = builder
            .object("form_zoom")
            .expect("Couldn't find 'form_zoom' in person_avatar_edit_popup.ui");

        let form_submit: Button = builder
            .object("form_submit")
            .expect("Couldn't find 'form_submit' in person_new_view.ui");

        let dict = VariantDict::new(None);
        dict.insert_value("person", &person.to_variant());
        let params = dict.end();

        form_submit.set_action_target_value(Some(&params));

        let loader = PixbufLoader::new();

        let buf = fs::read(avatar_path).unwrap();
        loader.write(&buf).unwrap();
        loader.close().unwrap();

        let image = loader.pixbuf().unwrap();

        let editor = AvatarEditor::new(
            &form_avatar,
            &form_zoom,
            image,
        );

        let _self = Self {
            root,
            form_submit,
            editor,
        };

        register_person_avatar_edit_actions(&_self, fs, db);

        _self
    }
}
