use std::env;
use std::path::{Path, PathBuf};
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::windows::main_window::MainWindow;
use gio::prelude::{ActionMapExt, Cast, FileExt, ListModelExt};
use gio::{File, SimpleAction, SimpleActionGroup};
use gio::glib::{VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, FileChooserExt, FileChooserExtManual, IsA, NativeDialogExt, ObjectExt, ToVariant, WidgetExt};
use gtk4::{FileChooserAction, FileChooserNative, ResponseType, StackPage, Widget, Window};
use uv_format::FileSystem;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::media_categories_edit_popup::MediaCategoriesEditPopup;
use crate::gtk4::components::media_tags_edit_popup::MediaTagsEditPopup;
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

                    let Some(window) = get_window(&container_view.root) else {
                        return;
                    };

                    let dialog = FileChooserNative::new(Some("Open File"), Some(&window), FileChooserAction::Open, Some("Open"), Some("Cancel"));

                    let default_path = if let Ok(sudo_user) = env::var("SUDO_USER") {
                        let user_home = format!("/home/{}", sudo_user);
                        Path::new(&user_home).to_path_buf()
                    } else {
                        env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/"))
                    };

                    dialog.set_current_folder(Some(&File::for_path(default_path))).unwrap();
                    //dialog.set_current_folder(Some(&default_path));

                    let filter = gtk4::FileFilter::new();

                    filter.set_name(Some("Image Files (JPEG, JPG, GIF, PNG)"));

                    filter.add_pattern("*.jpeg");
                    filter.add_pattern("*.JPEG");
                    filter.add_pattern("*.jpg");
                    filter.add_pattern("*.JPG");
                    filter.add_pattern("*.gif");
                    filter.add_pattern("*.GIF");
                    filter.add_pattern("*.png");
                    filter.add_pattern("*.PNG");

                    dialog.add_filter(&filter);

                    dialog.connect_response({
                        let popup_manager = container_view.popup_manager.clone();
                        let fs = container_view.fs.clone();
                        let db = container_view.db.clone();
                        move |dialog, response| {
                            if response == ResponseType::Accept {
                                if let Some(file) = dialog.file() {
                                    if let Some(path) = file.path() {
                                        popup_manager.show(&PersonAvatarEditPopup::from_person(&person, &path.display().to_string(), &fs, &db).root);
                                    }
                                }
                            }
                        }
                    });

                    dialog.show();
                    return;
                }
                "media_tags_edit_popup" => {
                    let Ok(Some(media)) = dict.lookup::<Media>("media") else {
                        return;
                    };

                    MediaTagsEditPopup::from_media(&media, &container_view.fs, &container_view.db).root
                }
                "media_categories_edit_popup" => {
                    let Ok(Some(media)) = dict.lookup::<Media>("media") else {
                        return;
                    };

                    MediaCategoriesEditPopup::from_media(&media, &container_view.fs, &container_view.db).root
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

fn get_window(widget: &impl IsA<Widget>) -> Option<Window> {
    widget.root()?.downcast::<Window>().ok()
}
