use std::env;
use std::path::{Path, PathBuf};
use gtk4::gio::{File, SimpleAction};
use gtk4::glib::{VariantDict, VariantTy};
use gtk4::prelude::{ActionMapExt, Cast, FileChooserExt, FileChooserExtManual, FileExt, GtkWindowExt, ListModelExt, NativeDialogExt, StyleContextExt, WidgetExt};
use gtk4::{glib, AboutDialog, FileChooserAction, FileChooserNative, ResponseType, Stack, StackPage, Widget, Window};
use gtk4::gdk::Texture;
use gtk4::glib::clone::Downgrade;
use uv_format::FileSystem;
use crate::gtk4::components::container_new_view::ContainerNewView;
use crate::gtk4::components::container_view::ContainerView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::open_container;
use crate::storage::header::HeaderVariant;

pub fn register_window_actions(window: &MainWindow) {
    let action = SimpleAction::new("open", None);
    action.connect_activate({
        let window = window.clone();
        move |_, _| {
            let dialog = FileChooserNative::new(Some("Open File"), Some(&window.window), FileChooserAction::Open, Some("Open"), Some("Cancel"));

            let default_path = if let Ok(sudo_user) = env::var("SUDO_USER") {
                let user_home = format!("/home/{}", sudo_user);
                Path::new(&user_home).to_path_buf()
            } else {
                env::var("HOME").map(PathBuf::from).unwrap_or_else(|_| PathBuf::from("/"))
            };

            dialog.set_current_folder(Some(&File::for_path(default_path))).unwrap();
            //dialog.set_current_folder(Some(&default_path));

            let filter = gtk4::FileFilter::new();

            filter.set_name(Some("UV Container"));
            filter.add_pattern("*.uv");

            dialog.connect_response({
                let window = window.clone();
                move |dialog, response| {
                    if response == ResponseType::Accept {
                        if let Some(file) = dialog.file() {
                            if let Some(path) = file.path() {
                                let exif = FileSystem::read_metadata(Path::new(&path)).expect("Unable to read metadata.");
                                window.stack.push_to_stack(Box::new(LockView::from_container(&window, &path.display().to_string(), &exif)));
                            }
                        }
                    }
                }
            });

            dialog.show();
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("show-about-dialog", None);
    action.connect_activate({
        let window = window.window.clone();
        move |_, _| {
            open_about_dialog(&window.upcast_ref());
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("minimize", None);
    action.connect_activate({
        let window = window.window.clone();
        move |_, _| {
            window.minimize();
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("maximize", None);
    action.connect_activate({
        let window = window.window.clone();
        move |_, _| {
            if window.is_maximized() {
                window.unmaximize();
                return;
            }

            window.maximize();
            //window.unfullscreen();
            //window.fullscreen();
        }
    });
    window.window.add_action(&action);
}

pub fn register_stack_actions(window: &MainWindow) {
    let action = SimpleAction::new("view", Some(&VariantTy::new("a{sv}").unwrap()));
    //let action = SimpleAction::new("open", Some(&glib::VariantTy::BYTE_STRING));//Some(&glib::VariantTy::ANY));
    action.connect_activate({
        let window = window.clone();
        move |_, param| {
            if let Some(param) = param {
                if let Some(dict) = param.get::<VariantDict>() {
                    if let Some(name) = dict.lookup::<String>("name").ok().unwrap() {
                        match name.as_str() {
                            "lock_view" => {
                                let container_path = dict.lookup::<String>("path").ok().unwrap().unwrap();
                                let meta = dict.lookup::<HeaderVariant>("meta").ok().unwrap().unwrap();
                                window.stack.push_to_stack(LockView::from_container(&window, &container_path, &meta.0).upcast());
                            }
                            "container_view" => {
                                let container_path = dict.lookup::<String>("path").ok().unwrap().unwrap();

                                let context = glib::MainContext::ref_thread_default();
                                context.spawn_local({
                                    let window = window.clone();
                                    async move {
                                        match open_container(Path::new(&container_path), None).await {
                                            Ok((fs, db)) => {
                                                window.stack.push_to_stack(ContainerView::from_container(&window, fs, db).upcast());
                                            }
                                            Err(e) if e.downcast_ref::<std::io::Error>()
                                                .is_some_and(|e| e.kind() == std::io::ErrorKind::WouldBlock) =>
                                            {
                                                window.stack.next_page();
                                            }
                                            Err(e) => {
                                                eprintln!("Failed to open container: {}", e);
                                            }
                                        }
                                    }
                                });
                            }
                            "container_new_view" => {
                                window.stack.push_to_stack(ContainerNewView::new(&window).upcast());
                            }
                            _ => unimplemented!()
                        }

                        //window.stack.push_to_stack(view);
                    }
                }
            }
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("update_navigation", Some(&VariantTy::new("(bbu)").unwrap()));
    action.connect_activate({
        let stack = window.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, param| {
            let (main_back, main_next) = stack.navigation_state();

            let (back, next) =
                if stack.visible_child_name().as_deref() == Some("container_view") {
                    let (container_back, container_next, count) = param
                        .and_then(|param| param.get::<(bool, bool, u32)>())
                        .unwrap_or((false, false, 1));

                    (
                        container_back || main_back,
                        container_next || (count == 1 && main_next),
                    )
                } else {
                    (main_back, main_next)
                };

            title_bar.back.set_sensitive(back);
            title_bar.next.set_sensitive(next);
        }
    });

    window.window.add_action(&action);

    let action = SimpleAction::new("refresh_navigation", None);
    action.connect_activate({
        let stack = window.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            if stack.visible_child_name().as_deref() == Some("container_view") {
                if let Some(child) = stack.visible_child() {
                    if child
                        .activate_action("container.update_navigation", None)
                        .is_ok()
                    {
                        return;
                    }
                }
            }

            let (back, next) = stack.navigation_state();

            title_bar.back.set_sensitive(back);
            title_bar.next.set_sensitive(next);
        }
    });

    window.window.add_action(&action);

    for name in ["back", "pop", "next"] {
        let action = SimpleAction::new(&format!("stack_{name}"), None);

        action.connect_activate({
            let stack = window.stack.clone();
            move |_, _| {
                match name {
                    "back" => {
                        stack.back_page();
                    }
                    "pop" => {
                        stack.pop_stack();
                    }
                    "next" => {
                        stack.next_page();
                    }
                    _ => {}
                }

                let _ = stack.activate_action("win.refresh_navigation", None);
            }
        });

        window.window.add_action(&action);
    }

    for name in ["back", "pop", "next"] {
        let action = SimpleAction::new(name, None);

        action.connect_activate({
            let stack = window.stack.clone();
            move |_, _| {
                if stack.visible_child_name().as_deref() == Some("container_view") {
                    if let Some(child) = stack.visible_child() {
                        if child
                            .activate_action(&format!("container.{name}"), None)
                            .is_ok()
                        {
                            return;
                        }
                    }
                }

                let _ = stack.activate_action(&format!("win.stack_{name}"), None);
            }
        });

        window.window.add_action(&action);
    }

    window.stack.connect_visible_child_notify(|stack| {
        let _ = stack.activate_action("win.refresh_navigation", None);
    });

    window.stack.pages().connect_items_changed({
        let stack = window.stack.downgrade();
        move |_, _, _, _| {
            if let Some(stack) = stack.upgrade() {
                let _ = stack.activate_action("win.refresh_navigation", None);
            }
        }
    });
}

pub fn open_about_dialog(window: &Window) {
    let icon_paintable = Texture::from_resource("/com/uv/rust/res/icons/ic_launcher.svg");

    let dialog = AboutDialog::builder()
        .transient_for(window)
        .modal(true)
        .program_name("UV")
        .version(format!("{}-{}-{}", env!("PROFILE"), env!("CARGO_PKG_VERSION"), "gtk4").as_str())
        .authors(vec!["DrBrad"])
        .comments("")
        .copyright("Copyright (c) 2026 UV")
        .license("Copyright (c) 2026 UV")
        .logo(&icon_paintable)
        .build();

    dialog.present();
}

