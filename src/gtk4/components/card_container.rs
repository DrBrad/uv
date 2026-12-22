use std::fs;
use gio::glib::{Variant, VariantDict};
use gtk4::{Builder, Button, Image, Label, ListBoxRow};
use gtk4::prelude::{ActionableExt, ToVariant};
use uv_format::FileSystem;
use crate::storage::filesystem::HeaderVariant;
use crate::utils::storage_calc::format_size;

#[derive(Clone)]
pub struct CardContainer {
    pub root: Button,
    pub title: Label,
    pub path: Label,
    pub size: Label,
    //pub description: Label
}

impl CardContainer {

    pub fn from_path(file_path: &str) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/card_container.ui");
        
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in card_container.ui");

        //root.style_context().add_class("any");
        //icon.set_resource(Some("/com/uv/rust/res/icons/ic_any.svg"));

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in card_container.ui");
        let header = FileSystem::read_metadata(file_path).expect("Couldn't read file metadata");
        title.set_label(&header.title);

        let path: Label = builder
            .object("path")
            .expect("Couldn't find 'path' in card_container.ui");
        path.set_label(file_path);

        let size: Label = builder
            .object("size")
            .expect("Couldn't find 'size' in card_container.ui");
        let metadata = fs::metadata(file_path).expect("Couldn't read metadata");
        size.set_label(&format_size(metadata.len()));

        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("lock_view"));
        dict.insert_value("path", &Variant::from(file_path));
        dict.insert_value("meta", &HeaderVariant::from(header).to_variant());
        let params = dict.end();

        root.set_action_target_value(Some(&params));

        Self {
            root,
            title,
            path,
            size
            //description
        }
    }
}
