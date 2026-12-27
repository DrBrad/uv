use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::{ActionMapExt, Cast, ListModelExt};
use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, ToVariant, WidgetExt};
use gtk4::StackPage;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::media_view::MediaView;
use crate::gtk4::components::person_avatar_edit_popup::PersonAvatarEditPopup;
use crate::gtk4::components::person_new_view::PersonNewView;
use crate::gtk4::components::person_view::PersonView;
use crate::models::media::Media;
use crate::models::person::Person;

pub fn register_container_actions(container_view: &ContainerView) {
    let actions = SimpleActionGroup::new();

    container_view.root.insert_action_group("container", Some(&actions));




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

    let action = SimpleAction::new("popup_open", Some(&VariantTy::new("a{sv}").unwrap()));
    action.connect_activate({
        let container_view = container_view.clone();
        move |_, param| {
            container_view.popup_manager.clear();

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
                "person_avatar_edit_popup" => {
                    let Ok(Some(person)) = dict.lookup::<Person>("person") else {
                        return;
                    };
                    PersonAvatarEditPopup::from_person(&person, &container_view.fs, &container_view.db).root
                }
                _ => return,
            };
            container_view.popup_manager.show(&view);
        }
    });
    actions.add_action(&action);


    let action = SimpleAction::new("popup_close", None);
    action.connect_activate({
        let container_view = container_view.clone();
        move |_, _| {
            container_view.popup_manager.close();
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("view", Some(&VariantTy::new("a{sv}").unwrap()));
    action.connect_activate({
        let container_view = container_view.clone();
        move |_, param| {
            container_view.popup_manager.close();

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

                    MediaView::from_media(&media, &container_view.fs, &container_view.db).upcast()
                }
                "person_view" => {
                    let Ok(Some(person)) = dict.lookup::<Person>("person") else {
                        return;
                    };

                    PersonView::from_person(&person, &container_view.fs, &container_view.db).upcast()
                }
                "person_new_view" => {
                    PersonNewView::new(&container_view.db).upcast()
                }
                _ => return,
            };

            container_view.stack.push_to_stack(view);

            let _ = container_view.stack.activate_action("container.update_navigation", None);
        }
    });

    actions.add_action(&action);

    let action = SimpleAction::new("update_navigation", None);
    action.connect_activate({
        let stack = container_view.stack.clone();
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

    for name in ["back", "pop", "next"] {
        let action = SimpleAction::new(name, None);

        action.connect_activate({
            let container_view = container_view.clone();
            move |_, _| {
                container_view.popup_manager.close();

                let handled = match name {
                    "back" => container_view.stack.back_page(),
                    "pop" => container_view.stack.pop_stack(),
                    "next" => container_view.stack.next_page(),
                    _ => false,
                };

                if !handled {
                    let fallback = match name {
                        "back" | "pop" => true,
                        "next" => container_view.stack.page_count() == 1,
                        _ => false,
                    };

                    if fallback {
                        let _ = container_view.stack.activate_action(&format!("win.stack_{name}"), None);

                        return;
                    }
                }

                let _ = container_view.stack.activate_action("container.update_navigation", None);
            }
        });

        actions.add_action(&action);
    }

    container_view.stack.connect_visible_child_notify(|stack| {
        let _ = stack.activate_action("container.update_navigation", None);
    });

    container_view.stack.pages().connect_items_changed({
        let stack = container_view.stack.downgrade();
        move |_, _, _, _| {
            if let Some(stack) = stack.upgrade() {
                let _ = stack.activate_action("container.update_navigation", None);
            }
        }
    });
}
