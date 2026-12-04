use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::main_view::MainView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::filesystem::FileSystem;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use gtk4::glib;

pub fn register_lock_actions(window: &MainWindow, lock_view: &LockView) {
    let actions = SimpleActionGroup::new();

    lock_view.root.insert_action_group("lock", Some(&actions));

    let action = SimpleAction::new("password_toggle", None);
    action.connect_activate({
        let password = lock_view.password.clone();
        let password_toggle = lock_view.password_toggle.clone();
        move |_, _| {
            match password.property::<bool>("visibility") {
                true => {
                    password.set_visibility(false);
                    password_toggle.set_resource(Some("/com/uv/rust/res/icons/ic_visible.svg"));
                }
                false => {
                    password.set_visibility(true);
                    password_toggle.set_resource(Some("/com/uv/rust/res/icons/ic_visible_off.svg"));
                }
            }
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("submit", None);
    action.connect_activate({
        let window = window.clone();
        let submit = lock_view.submit.clone();
        let password = lock_view.password.clone();
        let container_path = lock_view.container_path.clone();
        move |action, _| {
            submit.set_sensitive(false);

            glib::spawn_future_local({
                let window = window.clone();
                let submit = submit.clone();
                let password = password.text().to_string();
                let container_path = container_path.clone();
                async move {
                    println!("SUBMIT {}", password);

                    let result = gio::spawn_blocking(move || {
                        FileSystem::open(&container_path, &password)
                    }).await;

                    match result {
                        Ok(Ok(container)) => {
                            window.stack.pop_stack();
                            window.stack.push_to_stack(MainView::from_container(&window, container).upcast());
                        }
                        Ok(Err(e)) => {
                            eprintln!("Failed to open container: {}", e);
                        }
                        Err(_) => {
                            eprintln!("Background thread panicked");
                        }
                    }
                    submit.set_sensitive(true);
                }
            });
        }
    });
    actions.add_action(&action);
}
