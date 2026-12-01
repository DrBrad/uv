use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{Variant, VariantDict};
use gio::prelude::{ActionGroupExt, ActionMapExt};
use gtk4::{glib, Application};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use crate::gtk4::actions::window_actions::pop_stack;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::views::lock_view::LockView;
use crate::gtk4::views::main_view::MainView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::utils::filesystem::FileSystem;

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
                            pop_stack(&window.stack);

                            window.add_view(
                                MainView::from_container(&window, container)
                                    .upcast()
                            );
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
