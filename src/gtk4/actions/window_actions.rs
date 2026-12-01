use std::env;
use std::path::{Path, PathBuf};
use gtk4::gio::{File, SimpleAction};
use gtk4::glib::{VariantDict, VariantTy};
use gtk4::prelude::{ActionMapExt, Cast, FileChooserExt, FileChooserExtManual, FileExt, GtkWindowExt, ListModelExt, NativeDialogExt, StyleContextExt, WidgetExt};
use gtk4::{AboutDialog, FileChooserAction, FileChooserNative, ResponseType, Stack, StackPage, Widget, Window};
use gtk4::gdk::Texture;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::views::lock_view::LockView;
use crate::gtk4::views::main_view::MainView;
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

            /*
            let filter = FileFilter::new();

            filter.add_mime_type("application/vnd.tcpdump.pcap");
            filter.add_mime_type("application/x-pcapng");
            filter.add_mime_type("application/x-snoop");
            filter.add_mime_type("application/x-iptrace");
            filter.add_mime_type("application/x-lanalyzer");
            filter.add_mime_type("application/x-nettl");
            filter.add_mime_type("application/x-radcom");
            filter.add_mime_type("application/x-etherpeek");
            filter.add_mime_type("application/x-visualnetworks");
            filter.add_mime_type("application/x-netinstobserver");
            filter.add_mime_type("application/x-5view");
            filter.add_mime_type("application/x-tektronix-rf5");
            filter.add_mime_type("application/x-micropross-mplog");
            filter.add_mime_type("application/x-apple-packetlogger");
            filter.add_mime_type("application/x-endace-erf");
            filter.add_mime_type("application/ipfix");
            filter.add_mime_type("application/x-ixia-vwr");
            filter.set_name(Some("Pcap and Dump files"));
            dialog.add_filter(&filter);*/

            dialog.connect_response({
                let window = window.clone();
                move |dialog, response| {
                    if response == ResponseType::Accept {
                        if let Some(file) = dialog.file() {
                            if let Some(path) = file.path() {
                                //let view = Box::new(MainView::from_pcap(&window, &path));
                                //window.add_view(view);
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
                                let container_path = dict.lookup::<String>("container").ok().unwrap().unwrap();
                                LockView::from_container(&window, &container_path).upcast()
                            }
                            "main_view" => {
                                //let container_path = dict.lookup::<String>("container").ok().unwrap().unwrap();
                                //MainView::from_container(&window, &container_path).upcast()
                                unimplemented!()
                            }
                            _ => unimplemented!()
                        };

                        window.add_view(view);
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
            if let Some(current) = stack.visible_child() {
                let pages = stack.pages();
                for i in 0..pages.n_items() {
                    let page = pages.item(i).expect("Failed to get page")
                        .downcast::<StackPage>()
                        .expect("Item is not a StackPage");

                    if current.eq(&page.child()) && i > 0 {
                        stack.set_visible_child(&pages.item(i - 1).expect("Failed to get page")
                            .downcast::<StackPage>()
                            .expect("Item is not a StackPage").child());
                        title_bar.back.set_sensitive(false);
                        title_bar.next.set_sensitive(true);
                        break;
                    }
                }
            }
        }
    });
    window.window.add_action(&action);

    let action = SimpleAction::new("next", None);
    action.connect_activate({
        let stack = window.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            if let Some(current) = stack.visible_child() {
                let pages = stack.pages();
                for i in 0..pages.n_items() {
                    let page = pages.item(i).expect("Failed to get page")
                        .downcast::<StackPage>()
                        .expect("Item is not a StackPage");

                    if current.eq(&page.child()) && i < pages.n_items() - 1 {
                        stack.set_visible_child(&pages.item(i + 1).expect("Failed to get page")
                            .downcast::<StackPage>()
                            .expect("Item is not a StackPage").child());
                        title_bar.next.set_sensitive(false);
                        title_bar.back.set_sensitive(true);
                        break;
                    }
                }
            }
        }
    });
    window.window.add_action(&action);
}

pub fn pop_stack(window: &MainWindow) {
    let pages = window.stack.pages();

    if pages.n_items() <= 1 {
        return;
    }

    let page = pages.item(pages.n_items() - 1)
        .expect("Failed to get page")
        .downcast::<StackPage>()
        .expect("Item is not a StackPage");

    let eq = page.eq(&page.child());
    let name = page.name().unwrap().to_string();
    window.views.borrow().get(&name).unwrap().on_destroy();
    window.stack.remove(&page.child());
    window.views.borrow_mut().remove(&name);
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

