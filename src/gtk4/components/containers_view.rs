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
use crate::gtk4::components::card_container::CardContainer;
use crate::gtk4::components::card_container_new::CardContainerNew;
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

        match fs::read_dir(CONTAINER_PATH) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            let file_path = entry.path();

                            if file_path.is_file() && file_path.extension()
                                    .and_then(|ext| ext.to_str())
                                    .is_some_and(|ext| ext.eq_ignore_ascii_case("uv")) {
                                containers_list.append(&CardContainer::from_path(&file_path.display().to_string()).root);
                            }
                        }
                        Err(e) => {
                            eprintln!("Failed to read directory entry: {}", e);
                        }
                    }
                }
            }
            Err(e) => {
                eprintln!("Failed to read directory entry: {}", e);
            }
        }

        containers_list.append(&CardContainerNew::new().root);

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

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
