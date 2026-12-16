use gio::glib::{Variant, VariantDict};
use crate::storage::filesystem::FileSystem;
use gtk4::{Builder, Button, Image, Label, ListBoxRow};
use gtk4::prelude::ActionableExt;

#[derive(Clone)]
pub struct CardContainerNew {
    pub root: Button,
}

impl CardContainerNew {

    pub fn new() -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/card_container_new.ui");
        
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in card_container_new.ui");

        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("container_new_view"));
        //dict.insert_value("path",  &Variant::from(file_path));
        let params = dict.end();

        root.set_action_target_value(Some(&params));

        Self {
            root
            //description
        }
    }
}
