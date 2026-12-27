use std::cell::RefCell;
use std::rc::Rc;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, TextBufferExt, TextViewExt, WidgetExt};
use gtk4::glib;
use uv_format::{EncryptionAlgorithm, FileSystem};
use crate::CONTAINER_PATH;
use crate::gtk4::components::container_new_view::ContainerNewView;
use crate::gtk4::components::inter::popup_manager::PopupManager;
use crate::gtk4::components::person_details_view::PersonDetailsView;
use crate::gtk4::components::person_new_view::PersonNewView;
use crate::models::person::{HairColor, Person, PersonInput, Race};
use crate::storage::container::create_container;
use crate::storage::database::container_database::ContainerDatabase;

pub fn register_person_details_actions(person_details_view: &PersonDetailsView, db: &Rc<RefCell<ContainerDatabase>>) {
    let actions = SimpleActionGroup::new();

    person_details_view.root.insert_action_group("person_details", Some(&actions));

    let action = SimpleAction::new("submit", Some(&VariantTy::new("a{sv}").unwrap()));
    action.connect_activate({
        let db = db.clone();

        let form_submit = person_details_view.form_submit.clone();
        let form_fname = person_details_view.form_fname.clone();
        let form_lname = person_details_view.form_lname.clone();
        let form_age = person_details_view.form_age.clone();
        let form_race = person_details_view.form_race.clone();
        let form_hair_color = person_details_view.form_hair_color.clone();
        let form_notes = person_details_view.form_notes.clone();

        move |_, param| {
            form_submit.set_sensitive(false);

            let Some(param) = param else {
                form_submit.set_sensitive(true);
                return;
            };

            let Some(dict) = param.get::<VariantDict>() else {
                form_submit.set_sensitive(true);
                return;
            };

            let Ok(Some(person)) = dict.lookup::<Person>("person") else {
                form_submit.set_sensitive(true);
                return;
            };

            let Some(first_name) = optional_text(&form_fname.text()) else {
                form_submit.set_sensitive(true);
                return;
            };

            let race_id = if form_race.selected() == 0 {
                None
            } else {
                Some(Race::from(form_race.selected() as i64))
            };

            let hair_color_id = if form_hair_color.selected() == 0 {
                None
            } else {
                Some(HairColor::from(form_hair_color.selected() as i64))
            };

            let buffer = form_notes.buffer();
            let notes = optional_text(&buffer.text(
                &buffer.start_iter(),
                &buffer.end_iter(),
                true
            ).to_string());

            let person_input = PersonInput {
                first_name,
                last_name: optional_text(&form_lname.text()),
                age: form_age.text().trim().parse::<i64>().ok(),
                avatar: person.avatar.clone(),
                notes,
                race_id,
                hair_color_id,
            };

            glib::spawn_future_local({
                let db = db.clone();
                let form_submit = form_submit.clone();
                async move {
                    if let Err(e) = db.borrow_mut().update_person(person.id, &person_input) {
                        eprintln!("Failed to update database: {}", e);
                        form_submit.set_sensitive(true);
                        return;
                    }

                    if let Err(e) = db.borrow_mut().save().await {
                        eprintln!("Unable to save database: {}", e);
                    }
                    form_submit.set_sensitive(true);
                }
            });
        }
    });
    actions.add_action(&action);
}

fn optional_text(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
