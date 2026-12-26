use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::write_media;
use crate::storage::database::container_database::ContainerDatabase;
use gio::prelude::FileExt;
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{Cast, EditableExt, StaticType, WidgetExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget, Entry, DropDown, TextView};
use std::cell::RefCell;
use std::rc::Rc;
use crate::models::person::Person;

#[derive(Clone)]
pub struct PersonNewPopup {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl PersonNewPopup {

    pub fn new() -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_new_popup.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/form.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_new_popup.ui");

        let form_fname: Entry = builder
            .object("form_fname")
            .expect("Couldn't find 'form_fname' in person_new_popup.ui");

        let form_lname: Entry = builder
            .object("form_lname")
            .expect("Couldn't find 'form_lname' in person_new_popup.ui");

        let form_age: Entry = builder
            .object("form_age")
            .expect("Couldn't find 'form_age' in person_new_popup.ui");

        let form_race: DropDown = builder
            .object("form_race")
            .expect("Couldn't find 'form_race' in person_new_popup.ui");

        let form_hair_color: DropDown = builder
            .object("form_hair_color")
            .expect("Couldn't find 'form_hair_color' in person_new_popup.ui");

        let form_notes: TextView = builder
            .object("form_notes")
            .expect("Couldn't find 'form_notes' in person_new_popup.ui");

        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            //sidebar,
            //event_listener
        }
    }
}
