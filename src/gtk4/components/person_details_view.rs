use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::write_media;
use crate::storage::database::container_database::ContainerDatabase;
use gio::prelude::{FileExt, ToVariant};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{Cast, EditableExt, StaticType, TextViewExt, WidgetExt, TextBufferExt, ActionableExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget, Entry, DropDown, TextView};
use std::cell::RefCell;
use std::rc::Rc;
use gio::glib::{Variant, VariantDict};
use uv_format::FileSystem;
use crate::gtk4::actions::person_details_actions::register_person_details_actions;
use crate::models::person::Person;

#[derive(Clone)]
pub struct PersonDetailsView {
    pub root: gtk4::Box,
    pub form_fname: Entry,
    pub form_lname: Entry,
    pub form_age: Entry,
    pub form_race: DropDown,
    pub form_hair_color: DropDown,
    pub form_notes: TextView,
    pub form_submit: Button,
}

impl PersonDetailsView {

    pub fn from_person(person: &Person, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_details_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/form.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_details_view.ui");

        let form_fname: Entry = builder
            .object("form_fname")
            .expect("Couldn't find 'form_fname' in person_details_view.ui");
        form_fname.set_text(&person.first_name);

        let form_lname: Entry = builder
            .object("form_lname")
            .expect("Couldn't find 'form_lname' in person_details_view.ui");
        form_lname.set_text(&person.last_name.as_deref().unwrap_or_default());

        let form_age: Entry = builder
            .object("form_age")
            .expect("Couldn't find 'form_age' in person_details_view.ui");
        if person.age.is_some() {
            form_age.set_text(&person.age.unwrap().to_string());
        }

        let form_race: DropDown = builder
            .object("form_race")
            .expect("Couldn't find 'form_race' in person_details_view.ui");
        if person.race_id.is_some() {
            form_race.set_selected(person.race_id.unwrap().value() as u32);
        }

        let form_hair_color: DropDown = builder
            .object("form_hair_color")
            .expect("Couldn't find 'form_hair_color' in person_details_view.ui");
        if person.hair_color_id.is_some() {
            form_hair_color.set_selected(person.hair_color_id.unwrap().value() as u32);
        }

        let form_notes: TextView = builder
            .object("form_notes")
            .expect("Couldn't find 'form_notes' in person_details_view.ui");
        form_notes.buffer().set_text(&person.notes.as_deref().unwrap_or_default());

        let form_submit: Button = builder
            .object("form_submit")
            .expect("Couldn't find 'form_submit' in person_new_view.ui");

        let dict = VariantDict::new(None);
        dict.insert_value("person", &person.to_variant());
        let params = dict.end();

        form_submit.set_action_target_value(Some(&params));

        let _self = Self {
            root,
            form_fname,
            form_lname,
            form_age,
            form_race,
            form_hair_color,
            form_notes,
            form_submit,
        };

        register_person_details_actions(&_self, db);

        _self
    }
}

impl Stackable for PersonDetailsView {

    fn get_name(&self) -> String {
        String::from("person_details_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
