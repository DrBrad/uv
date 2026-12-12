use std::env;
use std::path::{Path, PathBuf};
use gtk4::gio::{File, SimpleAction};
use gtk4::glib::{VariantDict, VariantTy};
use gtk4::prelude::{ActionMapExt, Cast, FileChooserExt, FileChooserExtManual, FileExt, GtkWindowExt, ListModelExt, NativeDialogExt, StyleContextExt, WidgetExt};
use gtk4::{AboutDialog, FileChooserAction, FileChooserNative, ResponseType, Stack, StackPage, Widget, Window};
use gtk4::gdk::Texture;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::title_bar::TitleBar;
use crate::gtk4::windows::main_window::MainWindow;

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
                                window.stack.push_to_stack(Box::new(LockView::from_container(&window, &path.display().to_string())));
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
                        let view = match name.as_str() {
                            "lock_view" => {
                                let container_path = dict.lookup::<String>("path").ok().unwrap().unwrap();
                                LockView::from_container(&window, &container_path).upcast()
                            }
                            "fs_view" => {
                                //let container_path = dict.lookup::<String>("container").ok().unwrap().unwrap();
                                //MainView::from_container(&window, &container_path).upcast()
                                unimplemented!()
                            }
                            _ => unimplemented!()
                        };

                        window.stack.push_to_stack(view);
                    }
                }
            }
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("back", None);
    action.connect_activate({
        let stack = window.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            match stack.visible_child_name().as_deref() {
                Some("fs_view") => {
                    println!("FS VIEW");
                }
                Some(_) => {
                    back_pressed(&stack, &title_bar);
                }
                None => {}
            }
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("next", None);
    action.connect_activate({
        let stack = window.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            match stack.visible_child_name().as_deref() {
                Some("fs_view") => {
                    println!("FS VIEW");
                }
                Some(_) => {
                    next_pressed(&stack, &title_bar);
                }
                None => {}
            }
        }
    });
    window.window.add_action(&action);
}

fn back_pressed(stack: &Stack, title_bar: &TitleBar) {
    if let Some(current) = stack.visible_child() {
        let pages = stack.pages();
        let count = pages.n_items();

        let index = (0..count).find(|&i| {
            pages.item(i)
                .and_then(|item| item.downcast::<StackPage>().ok())
                .is_some_and(|page| current.eq(&page.child()))
        });

        if let Some(i) = index {
            if i > 0 {
                let previous = pages.item(i - 1)
                    .expect("Failed to get previous page")
                    .downcast::<StackPage>()
                    .expect("Item is not a StackPage");

                stack.set_visible_child(&previous.child());

                title_bar.back.set_sensitive(i > 1);
                title_bar.next.set_sensitive(true);
            }
        }
    }
}

fn next_pressed(stack: &Stack, title_bar: &TitleBar) {
    if let Some(current) = stack.visible_child() {
        let pages = stack.pages();
        let count = pages.n_items();

        let index = (0..count).find(|&i| {
            pages.item(i)
                .and_then(|item| item.downcast::<StackPage>().ok())
                .is_some_and(|page| current.eq(&page.child()))
        });

        if let Some(i) = index {
            if i + 1 < count {
                let next = pages.item(i + 1)
                    .expect("Failed to get next page")
                    .downcast::<StackPage>()
                    .expect("Item is not a StackPage");

                stack.set_visible_child(&next.child());

                title_bar.back.set_sensitive(true);
                title_bar.next.set_sensitive(i + 2 < count);
            }
        }
    }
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

