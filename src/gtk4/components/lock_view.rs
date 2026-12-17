use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;
use std::rc::Rc;
use gio::glib::{Variant, VariantDict};
use gio::prelude::{ActionGroupExt, FileExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Image, Entry, Label};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, EditableExt, EntryExt, ListBoxRowExt, ObjectExt, StyleContextExt, WidgetExt};
use crate::CONTAINER_PATH;
use crate::gtk4::actions::lock_actions::register_lock_actions;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::filesystem::FileSystem;

pub struct LockView {
    pub root: gtk4::Box,
    pub title: Label,
    pub form_password: Entry,
    pub form_password_toggle: Image,
    pub form_submit: Button,
    pub container_path: String
}

impl LockView {

    pub fn from_container(window: &MainWindow, container_path: &str) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/lock_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/form.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in lock_view.ui");

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in lock_view.ui");
        title.set_label(&FileSystem::read_title(container_path).expect("Couldn't read title"));

        let form_password: Entry = builder
            .object("form_password")
            .expect("Couldn't find 'form_password' in lock_view.ui");

        let form_password_toggle: Image = builder
            .object("form_password_toggle")
            .expect("Couldn't find 'form_password_toggle' in lock_view.ui");

        let form_submit: Button = builder
            .object("form_submit")
            .expect("Couldn't find 'form_submit' in lock_view.ui");

        form_password.connect_activate({
            let submit = form_submit.clone();
            move |_| {
                submit.emit_clicked();
            }
        });

        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            title,
            form_password,
            form_password_toggle,
            form_submit,
            container_path: container_path.to_string()
            //sidebar,
            //event_listener
        };

        register_lock_actions(&window, &_self);

        _self
    }
}

impl Stackable for LockView {

    fn get_name(&self) -> String {
        String::from("lock_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
