use std::path::Path;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use gtk4::glib;
use uv_format::FileSystem;
use crate::storage::container::open_container;

pub fn register_lock_actions(window: &MainWindow, lock_view: &LockView) {
    let actions = SimpleActionGroup::new();

    lock_view.root.insert_action_group("lock", Some(&actions));

    let action = SimpleAction::new("password_toggle", None);
    action.connect_activate({
        let form_password = lock_view.form_password.clone();
        let form_password_toggle = lock_view.form_password_toggle.clone();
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
        let form_submit = lock_view.form_submit.clone();
        let form_password = lock_view.form_password.clone();
        let container_path = lock_view.container_path.clone();
        move |action, _| {
            form_submit.set_sensitive(false);

            glib::spawn_future_local({
                let window = window.clone();
                let form_submit = form_submit.clone();
                let form_password = form_password.text().to_string();
                let container_path = container_path.clone();
                async move {
                    match open_container(Path::new(&container_path), Some(form_password.as_str())).await {
                        Ok((fs, db)) => {
                            window.stack.pop_stack();
                            window.stack.push_to_stack(ContainerView::from_container(&window, fs, db).upcast());
                        }
                        Err(e) => {
                            form_submit.set_sensitive(true);
                            eprintln!("Failed to open container: {}", e);
                        }
                    }

                    /*
                    match gio::spawn_blocking(move || {
                        open_container(Path::new(&container_path), Some(form_password.as_str()))
                    }).await {
                        Ok(Ok((fs, db))) => {
                            window.stack.pop_stack();
                            window.stack.push_to_stack(ContainerView::from_container(&window, fs, db).await.upcast());
                        }
                        Ok(Err(e)) => {
                            eprintln!("Failed to open container: {}", e);
                        }
                        Err(_) => {
                            eprintln!("Background thread panicked");
                        }
                    }*/

                    //form_submit.set_sensitive(true);
                }
            });
        }
    });
    actions.add_action(&action);
}
