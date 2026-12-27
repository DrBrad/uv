use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use gtk4::glib;
use uv_format::{EncryptionAlgorithm, FileSystem};
use crate::CONTAINER_PATH;
use crate::gtk4::components::container_new_view::ContainerNewView;
use crate::gtk4::components::inter::popup_manager::PopupManager;
use crate::gtk4::components::person_new_popup::PersonNewPopup;
use crate::storage::container::create_container;

pub fn register_person_new_actions(person_new_popup: &PersonNewPopup, popup_manager: &PopupManager) {
    let actions = SimpleActionGroup::new();

    person_new_popup.root.insert_action_group("person_new", Some(&actions));

    let action = SimpleAction::new("submit", None);
    action.connect_activate({
        //let person_new_popup = person_new_popup.clone();
        let form_submit = person_new_popup.form_submit.clone();
        let form_fname = person_new_popup.form_fname.clone();
        let form_lname = person_new_popup.form_lname.clone();
        let form_age = person_new_popup.form_age.clone();
        let form_race = person_new_popup.form_race.clone();
        let form_hair_color = person_new_popup.form_hair_color.clone();
        let form_notes = person_new_popup.form_notes.clone();
        move |action, _| {
            form_submit.set_sensitive(false);

            //let _ = person_new_popup.root.activate_action("container.popup_close", None);

            //popup_manager.close();

            form_submit.set_sensitive(true);
        }
    });
    actions.add_action(&action);
}
