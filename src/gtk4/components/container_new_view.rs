use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::FileExt;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Image, Entry, Label, DropDown};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, EditableExt, EntryExt, ListBoxRowExt, ObjectExt, StyleContextExt, WidgetExt};
use std::cell::RefCell;
use std::rc::Rc;
use crate::gtk4::actions::container_actions::register_container_stack_actions;
use crate::gtk4::actions::container_new_actions::register_container_new_actions;

#[derive(Clone)]
pub struct ContainerNewView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    pub form_title: Entry,
    pub form_algorithm: DropDown,
    pub form_password: Entry,
    pub form_password_toggle: Image,
    pub form_rpassword: Entry,
    pub form_submit: Button,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl ContainerNewView {

    pub fn new(window: &MainWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/container_new_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/form.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in container_new_view.ui");


        let form_algorithm: DropDown = builder
            .object("form_algorithm")
            .expect("Couldn't find 'form_algorithm' in container_new_view.ui");

        let form_passwords: gtk4::Box = builder
            .object("form_passwords")
            .expect("Couldn't find 'form_passwords' in container_new_view.ui");

        form_algorithm.connect_selected_notify(move |dropdown| {
            match dropdown.selected() {
                0 => {
                    form_passwords.set_visible(false);
                    println!("No encryption selected")
                }
                1 => {
                    form_passwords.set_visible(true);
                    println!("AES-256-GCM selected")
                }
                _ => println!("Unknown algorithm"),
            }
        });


        let form_title: Entry = builder
            .object("form_title")
            .expect("Couldn't find 'form_title' in container_new_view.ui");

        let form_password: Entry = builder
            .object("form_password")
            .expect("Couldn't find 'form_password' in container_new_view.ui");

        let form_password_toggle: Image = builder
            .object("form_password_toggle")
            .expect("Couldn't find 'form_password_toggle' in container_new_view.ui");

        let form_rpassword: Entry = builder
            .object("form_rpassword")
            .expect("Couldn't find 'form_rpassword' in container_new_view.ui");

        let form_submit: Button = builder
            .object("form_submit")
            .expect("Couldn't find 'form_submit' in container_new_view.ui");

        form_rpassword.connect_activate({
            let submit = form_submit.clone();
            move |_| {
                submit.emit_clicked();
            }
        });

        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            form_title,
            form_algorithm,
            form_password,
            form_password_toggle,
            form_rpassword,
            form_submit
            //sidebar,
            //event_listener
        };

        register_container_new_actions(window, &_self);

        _self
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
