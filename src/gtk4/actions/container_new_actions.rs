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
use crate::storage::container::create_container;

pub fn register_container_new_actions(window: &MainWindow, container_new_view: &ContainerNewView) {
    let actions = SimpleActionGroup::new();

    container_new_view.root.insert_action_group("container_new", Some(&actions));

    let action = SimpleAction::new("password_toggle", None);
    action.connect_activate({
        let form_password = container_new_view.form_password.clone();
        let form_password_toggle = container_new_view.form_password_toggle.clone();
        move |_, _| {
            match form_password.property::<bool>("visibility") {
                true => {
                    form_password.set_visibility(false);
                    form_password_toggle.set_icon_name(Some("reveal-symbolic"));
                }
                false => {
                    form_password.set_visibility(true);
                    form_password_toggle.set_icon_name(Some("conceal-symbolic"));
                }
            }
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("submit", None);
    action.connect_activate({
        let window = window.clone();
        let form_submit = container_new_view.form_submit.clone();
        let form_title = container_new_view.form_title.clone();
        let form_algorithm = container_new_view.form_algorithm.clone();
        let form_password = container_new_view.form_password.clone();
        let form_rpassword = container_new_view.form_rpassword.clone();
        move |_, _| {
            form_submit.set_sensitive(false);

            let Some(form_title) = optional_text(&form_title.text()) else {
                form_submit.set_sensitive(true);
                return;
            };

            let form_algorithm = EncryptionAlgorithm::try_from(form_algorithm.selected() as u8).unwrap();
            let form_password = form_password.text().to_string();

            if form_algorithm != EncryptionAlgorithm::None {
                let form_rpassword = form_rpassword.text().to_string();

                if form_password != form_rpassword {
                    form_submit.set_sensitive(true);
                    return;
                }
            }

            let context = glib::MainContext::ref_thread_default();
            context.spawn_local({
                let window = window.clone();
                let form_submit = form_submit.clone();
                async move {
                    match if form_algorithm.is_encrypted() {
                        create_container(&form_title, Some(&form_password), form_algorithm)
                    } else {
                        create_container(&form_title, None, form_algorithm)
                    }.await {
                        Ok((fs, db)) => {
                            window.stack.pop_stack();
                            window.stack.push_to_stack(ContainerView::from_container(&window, fs, db).upcast());
                        }
                        Err(e) => {
                            form_submit.set_sensitive(true);
                            eprintln!("Failed to create container: {}", e);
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
