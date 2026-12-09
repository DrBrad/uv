use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use gio::glib::{Variant, VariantDict};
use gio::prelude::{ActionGroupExt, FileExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, FlowBox};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, ListBoxRowExt, StyleContextExt, WidgetExt};
use crate::CONTAINER_PATH;
use crate::gtk4::components::container_list_item::ContainerListItem;
use crate::gtk4::components::container_list_new::ContainerListNew;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;

pub struct ContainersView {
    pub root: gtk4::Box
}

impl ContainersView {

    pub fn new(window: &MainWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/containers_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/containers_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in containers_view.ui");


        let containers_list: FlowBox = builder
            .object("containers_list")
            .expect("Couldn't find 'containers_list' in containers_view.ui");

        containers_list.insert(&ContainerListItem::from_path("./containers/test.uv").root, -1);

        containers_list.append(&ContainerListNew::new().root);

        //containers_list.set_selection_mode(gtk4::SelectionMode::Single);
/*
        let mut containers = Vec::new();
        match fs::read_dir(CONTAINER_PATH) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            let file_path = entry.path();

                            if file_path.is_file() {
                                let container_path = file_path.display().to_string();
                                let container_item = ContainerListItem::from_path(&container_path);
                                containers_list.append(&container_item.root);
                                containers.push(container_path);
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to read directory entry: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to open directory '{}': {}", CONTAINER_PATH, e);
            }
        }


        containers_list.connect_row_activated({
            let window = window.window.clone();
            move |_, row| {
                let dict = VariantDict::new(None);
                dict.insert_value("name", &Variant::from("lock_view"));
                dict.insert_value("container", &Variant::from(&containers[row.index() as usize]));
                let params = dict.end();
                ActionGroupExt::activate_action(&window, "view", Some(&params));
            }
        });
*/
        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            //sidebar,
            //event_listener
        }
    }
}

impl Stackable for ContainersView {

    fn get_name(&self) -> String {
        String::from("containers_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn on_create(&self) {
        //(self.show_title_bar)(true);
    }

    fn on_resume(&self) {
        //(self.show_title_bar)(true);
    }

    fn on_pause(&self) {
        //(self.show_title_bar)(false);
    }

    fn on_destroy(&self) {
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
