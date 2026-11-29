use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, StyleContextExt, WidgetExt};
use crate::CONTAINER_PATH;
use crate::gtk4::views::container_list_item::ContainerListItem;
use crate::gtk4::views::inter::stackable::Stackable;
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



        let containers_list: ListBox = builder
            .object("containers_list")
            .expect("Couldn't find 'containers_list' in containers_view.ui");
        containers_list.set_selection_mode(gtk4::SelectionMode::Single);




        /*
        devices_list.connect_row_activated({
            let window = window.window.clone();
            let devices = devices.clone();
            move |_, row| {
                let mut dict = VariantDict::new(None);
                dict.insert_value("name", &Variant::from("main_view"));

                if row.index() > 0 {
                    dict.insert_value("type", &Variant::from("device"));
                    dict.insert_value("device", &Variant::from(&devices[row.index() as usize - 1].serialize().as_slice()));
                    let params = dict.end();

                    ActionGroupExt::activate_action(&window, "view", Some(&params));
                    return;
                }

                dict.insert_value("type", &Variant::from("any"));
                let params = dict.end();

                ActionGroupExt::activate_action(&window, "view", Some(&params));
            }
        });
        */

        /*
        let mut container_list_item = Vec::new();
        let mut if_map = Vec::new();

        let container_item = ContainerListItem::new();
        containers_list.append(&container_item.root);
        if_map.push((0, -1));
        container_list_item.push(container_item);
        */



        match fs::read_dir(CONTAINER_PATH) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            let file_path = entry.path();

                            if file_path.is_file() {
                                match fs::canonicalize(&file_path) {
                                    Ok(full_path) => {
                                        println!("{}", full_path.display());
                                        let container_item = ContainerListItem::from_path(full_path);
                                        containers_list.append(&container_item.root);
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to resolve full path: {}", e);
                                    }
                                }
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




        /*
        let mut i = 1;
        devices.iter().for_each(|device| {
            if device.get_flags().contains(&InterfaceFlags::Running) {
                if_map.push((i, device.get_index()));
            }
            i += 1;

            let device_item = DeviceListItem::from_device(device);
            devices_list.append(&device_item.root);
            device_list_item.push(device_item);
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
}
