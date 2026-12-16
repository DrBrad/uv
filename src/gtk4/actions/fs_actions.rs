use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::fs_view::FileSystemView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::filesystem::FileSystem;
use gio::prelude::{ActionMapExt, Cast, ListModelExt};
use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, ToVariant, WidgetExt};
use gtk4::StackPage;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::media_view::MediaView;
use crate::gtk4::components::person_view::PersonView;
use crate::models::media::Media;
use crate::models::person::Person;

pub fn register_fs_actions(window: &MainWindow) {
    let actions = SimpleActionGroup::new();

    //main_view.root.insert_action_group("fs", Some(&actions));



    let action = SimpleAction::new("import", None);
    action.connect_activate({
        move |_, _| {
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("export", None);
    action.connect_activate({
        move |_, _| {
        }
    });
    actions.add_action(&action);
}

pub fn register_fs_stack_actions(fs_view: &FileSystemView) {
    let actions = SimpleActionGroup::new();

    fs_view.root.insert_action_group("fs", Some(&actions));

    let action = SimpleAction::new("view", Some(&VariantTy::new("a{sv}").unwrap()));
    action.connect_activate({
        let fs_view = fs_view.clone();

        move |_, param| {
            let Some(param) = param else {
                return;
            };

            let Some(dict) = param.get::<VariantDict>() else {
                return;
            };

            let Ok(Some(name)) = dict.lookup::<String>("name") else {
                return;
            };

            let view = match name.as_str() {
                "media_view" => {
                    let Ok(Some(media)) = dict.lookup::<Media>("media") else {
                        return;
                    };

                    MediaView::from_media(&media, &*fs_view.fs.borrow(), &mut *fs_view.db.borrow_mut()).upcast()
                }

                "person_view" => {
                    let Ok(Some(person)) = dict.lookup::<Person>("person") else {
                        return;
                    };

                    PersonView::from_person(&person, &*fs_view.fs.borrow()).upcast()
                }

                _ => return,
            };

            fs_view.stack.push_to_stack(view);

            let _ = fs_view.stack.activate_action("fs.update_navigation", None);
        }
    });

    actions.add_action(&action);

    let action = SimpleAction::new("update_navigation", None);
    action.connect_activate({
        let stack = fs_view.stack.clone();

        move |_, _| {
            let (back, next) = stack.navigation_state();

            let params = (
                back,
                next,
                stack.page_count(),
            ).to_variant();

            let _ = stack.activate_action("win.update_navigation", Some(&params));
        }
    });

    actions.add_action(&action);

    for name in ["back", "next"] {
        let action = SimpleAction::new(name, None);

        action.connect_activate({
            let stack = fs_view.stack.clone();

            move |_, _| {
                let handled = match name {
                    "back" => stack.back_page(),
                    "next" => stack.next_page(),
                    _ => false,
                };

                if !handled {
                    let fallback = match name {
                        "back" => true,
                        "next" => stack.page_count() == 1,
                        _ => false,
                    };

                    if fallback {
                        let _ = stack.activate_action(&format!("win.stack_{name}"), None);

                        return;
                    }
                }

                let _ = stack.activate_action("fs.update_navigation", None);
            }
        });

        actions.add_action(&action);
    }

    fs_view.stack.connect_visible_child_notify(|stack| {
        let _ = stack.activate_action("fs.update_navigation", None);
    });

    fs_view.stack.pages().connect_items_changed({
        let stack = fs_view.stack.downgrade();

        move |_, _, _, _| {
            if let Some(stack) = stack.upgrade() {
                let _ = stack.activate_action("fs.update_navigation", None);
            }
        }
    });
}
