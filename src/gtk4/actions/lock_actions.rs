use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{Variant, VariantDict};
use gio::prelude::{ActionGroupExt, ActionMapExt};
use gtk4::Application;
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use crate::gtk4::views::lock_view::LockView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::utils::container::Container;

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
        let window = window.window.clone();
        let password = lock_view.password.clone();
        let container_path = lock_view.container_path.clone();
        move |_, _| {
            let password = password.text().to_string();
            println!("SUBMIT {}", password);

            match Container::open(&container_path, &password) {
                Ok(_) => {
                    println!("CONTAINER OPEN");

                    let mut dict = VariantDict::new(None);
                    dict.insert_value("name", &Variant::from("main_view"));
                    dict.insert_value("container", &Variant::from(&container_path));
                    let params = dict.end();
                    ActionGroupExt::activate_action(&window, "view", Some(&params));
                }
                Err(e) => {
                    eprintln!("Failed to open container: {}", e);
                }
            }
        }
    });
    actions.add_action(&action);
}
