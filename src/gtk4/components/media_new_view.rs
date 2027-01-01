use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::database::container_database::ContainerDatabase;
use gio::prelude::FileExt;
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{Cast, EditableExt, StaticType, WidgetExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget, Entry, DropDown, TextView};
use std::cell::RefCell;
use std::rc::Rc;
use uv_format::FileSystem;

#[derive(Clone)]
pub struct MediaNewView {
    pub root: gtk4::Box,
    pub form_submit: Button,
}

impl MediaNewView {

    pub fn new(db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_new_view.ui");

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in media_new_view.ui");

        let form_submit: Button = builder
            .object("form_submit")
            .expect("Couldn't find 'form_submit' in media_new_view.ui");

        let _self = Self {
            root,
            form_submit,
        };

        _self
    }
}

impl Stackable for MediaNewView {

    fn get_name(&self) -> String {
        String::from("media_new_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
