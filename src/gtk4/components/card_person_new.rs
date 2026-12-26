use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ActionableExt, ButtonExt, WidgetExt};

#[derive(Clone)]
pub struct CardPersonNew {
    pub root: Button
}

impl CardPersonNew {

    pub fn new() -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/card_person_new.ui");
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in card_person_new.ui");

        /*
        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("person_view_new"));
        let params = dict.end();

        root.set_action_target_value(Some(&params));
        */

        Self {
            root
        }
    }
}
