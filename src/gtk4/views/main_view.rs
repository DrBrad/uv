use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error;
use std::path::PathBuf;
use std::rc::Rc;
use gio::prelude::{FileExt, ListModelExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, Stack, StackPage, DropTarget};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, StaticType, StyleContextExt, WidgetExt};
use crate::db::media::{MediaInput, MediaType};
use crate::gtk4::views::containers_view::ContainersView;
use crate::gtk4::views::home_view::HomeView;
use crate::gtk4::views::inter::stack::Stacks;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::views::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::utils::container_database::ContainerDatabase;
use crate::utils::filesystem::FileSystem;
use crate::utils::sha256::SHA256;
use crate::utils::thumbnail::{image_thumbnail, video_thumbnail};

pub struct MainView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    pub stack: Stack,
    pub fs: Rc<RefCell<FileSystem>>,
    pub db: Rc<RefCell<ContainerDatabase>>,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl MainView {

    pub fn from_container(window: &MainWindow, fs: FileSystem) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/main_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/main_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in main_view.ui");

        let stack: Stack = builder
            .object("stack")
            .expect("Couldn't find 'stack' in main_view.ui");

        //activity_pane.set_child_shrink(content_pane.upcast_ref::<Container>(), false);
        //activity_pane.set_child_resize(content_pane.upcast_ref::<Container>(), true);

        if !fs.directory_exists("database").unwrap() {
            fs.create_directory("database").unwrap();
        }

        let db = ContainerDatabase::open(
            fs.clone(),
            "database/main.sqlite",
        ).unwrap();

        let fs = Rc::new(RefCell::new(fs));
        let db = Rc::new(RefCell::new(db));




        let drop_target = DropTarget::new(
            gdk::FileList::static_type(),
            gdk::DragAction::COPY,
        );

        drop_target.connect_drop({
            let fs = fs.clone();
            let db = db.clone();
            move |_, value, _x, _y| {
                let Ok(files) = value.get::<gdk::FileList>() else {
                    return false;
                };

                for file in files.files() {
                    if let Some(path) = file.path() {
                        if path.is_file() {
                            println!("File dropped: {}", path.display().to_string());
                            match SHA256::hash_file(&path) {
                                Ok(sha) => {
                                    let sha = SHA256::to_hex(&sha);

                                    let title = path.file_stem()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or_default();

                                    let extension = path.extension()
                                        .and_then(|s| s.to_str())
                                        .unwrap_or_default();

                                    let media_type_id = MediaType::from_extension(extension);
                                    match media_type_id {
                                        Some(media_type) => {
                                            let thumbnail_buf = match media_type.is_video() {
                                                true => video_thumbnail(&path).expect("Failed to thumbnail"),
                                                false => image_thumbnail(&path).expect("Failed to thumbnail.")
                                            };

                                            db.borrow().add_media(&MediaInput {
                                                title: title.to_string(),
                                                file: sha.clone(),
                                                media_type_id,
                                            }).expect("Unable to write to database.");
                                            db.borrow_mut().save().expect("Unable to save database.");

                                            let fs = fs.borrow();

                                            if !fs.directory_exists("media").expect("Failed to find media.") {
                                                fs.create_directory("media").expect("Failed to create directory.");
                                            }
                                            fs.write_file_from_disk(&path.display().to_string(), &format!("media/{}", sha)).expect("Unable to write file to container.");

                                            if !fs.directory_exists(".thumbnails").expect("Failed to find thumbnail.") {
                                                fs.create_directory(".thumbnails").expect("Failed to create directory.");
                                            }

                                            fs.write_file(&format!(".thumbnails/{}", sha), &thumbnail_buf).expect("Unable to write file to container.");

                                            println!("Wrote media to container.");
                                        }
                                        None => {}
                                    }
                                }
                                Err(e) => {
                                    eprintln!("{}", e);
                                }
                            }

                        } else if path.is_dir() {
                            println!("Directory dropped: {}", path.display());
                        }
                    }
                }

                true
            }
        });

        drop_target.connect_enter({
            let stack = stack.clone();

            move |_, _, _| {
                stack.add_css_class("drag-active");
                gdk::DragAction::COPY
            }
        });

        drop_target.connect_leave({
            let stack = stack.clone();

            move |_| {
                stack.remove_css_class("drag-active");
            }
        });

        stack.add_controller(drop_target);



        stack.push_to_stack(Box::new(HomeView::new(fs.clone(), db.clone())));

        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            stack,
            fs,
            db
            //sidebar,
            //event_listener
        };

        _self
    }
}

impl Stackable for MainView {

    fn get_name(&self) -> String {
        String::from("main_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn on_create(&self) {
        //(self.show_title_bar)(true);
    }

    fn on_resume(&self) {
        //(self.show_title_bar)(true);
    }

    fn on_pause(&self) {
        //(self.show_title_bar)(false);
    }

    fn on_destroy(&self) {
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
