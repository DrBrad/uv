use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::write_media;
use crate::storage::database::container_database::ContainerDatabase;
use crate::storage::filesystem::FileSystem;
use gio::prelude::FileExt;
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{Cast, StaticType, WidgetExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget};
use std::cell::RefCell;
use std::rc::Rc;
use crate::gtk4::actions::container_actions::register_container_stack_actions;

#[derive(Clone)]
pub struct ContainerNewView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl ContainerNewView {

    pub fn from_container(window: &MainWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/container_new_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/container_new_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in container_view.ui");


        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            //sidebar,
            //event_listener
        }
    }
}

impl Stackable for ContainerNewView {

    fn get_name(&self) -> String {
        String::from("container_new_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
