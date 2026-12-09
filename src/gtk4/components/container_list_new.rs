use gio::glib::{Variant, VariantDict};
use crate::storage::filesystem::FileSystem;
use gtk4::{Builder, Button, Image, Label, ListBoxRow};
use gtk4::prelude::ActionableExt;

#[derive(Clone)]
pub struct ContainerListNew {
    pub root: Button,
    pub title: Label,
}

impl ContainerListNew {

    pub fn new() -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/container_list_new.ui");
        
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in container_list_new.ui");

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in container_list_item.ui");

        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("lock_view"));
        //dict.insert_value("path",  &Variant::from(file_path));
        let params = dict.end();

        root.set_action_target_value(Some(&params));

        Self {
            root,
            title,
            //description
        }
    }
}
