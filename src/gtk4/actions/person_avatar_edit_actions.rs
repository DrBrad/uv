use std::cell::RefCell;
use std::rc::Rc;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{Error, Variant, VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, TextBufferExt, TextViewExt, WidgetExt};
use gtk4::glib;
use uv_format::{EncryptionAlgorithm, FileSystem};
use crate::CONTAINER_PATH;
use crate::gtk4::components::container_new_view::ContainerNewView;
use crate::gtk4::components::inter::popup_manager::PopupManager;
use crate::gtk4::components::person_avatar_edit_popup::PersonAvatarEditPopup;
use crate::gtk4::components::person_new_view::PersonNewView;
use crate::models::person::{HairColor, Person, PersonInput, Race};
use crate::storage::container::{create_container, write_person_avatar};
use crate::storage::database::container_database::ContainerDatabase;

pub fn register_person_avatar_edit_actions(person_avatar_edit: &PersonAvatarEditPopup, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) {
    let actions = SimpleActionGroup::new();

    person_avatar_edit.root.insert_action_group("person_avatar_edit", Some(&actions));

    let action = SimpleAction::new("submit", Some(&VariantTy::new("a{sv}").unwrap()));
    action.connect_activate({
        let fs = fs.clone();
        let db = db.clone();

        let root = person_avatar_edit.root.clone();
        let form_submit = person_avatar_edit.form_submit.clone();
        let editor = person_avatar_edit.editor.clone();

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

            let Ok(buf) = editor.crop(512).save_to_bufferv("png", &[]) else {
                form_submit.set_sensitive(true);
                return;
            };

            glib::spawn_future_local({
                let fs = fs.clone();
                let db = db.clone();
                let root = root.clone();
                let form_submit = form_submit.clone();
                async move {
                    match write_person_avatar(&person, &buf, &fs, &mut *db.borrow_mut()).await {
                        Ok(_) => {
                            let _ = root.activate_action("container.popup_close", None);
                        }
                        Err(e) => {
                            form_submit.set_sensitive(true);
                            eprintln!("{}", e);
                        }
                    }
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
