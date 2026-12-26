use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::write_media;
use crate::storage::database::container_database::ContainerDatabase;
use gio::prelude::FileExt;
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{Cast, StaticType, WidgetExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget, glib};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use gstreamer::context;
use rusqlite::fallible_iterator::FallibleIterator;
use uv_format::FileSystem;
use crate::gtk4::actions::container_actions::register_container_stack_actions;
use crate::gtk4::components::inter::popup_manager::PopupManager;

#[derive(Clone)]
pub struct ContainerView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    pub stack: Stack,
    pub fs: Rc<FileSystem>,
    pub db: Rc<RefCell<ContainerDatabase>>,
    pub popup_manager: PopupManager,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl ContainerView {

    pub fn from_container(window: &MainWindow, fs: FileSystem, db: ContainerDatabase) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/container_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/container_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in container_view.ui");

        let popup_manager = PopupManager::new(&builder);

        let stack: Stack = builder
            .object("stack")
            .expect("Couldn't find 'stack' in container_view.ui");




        let home: Button = builder
            .object("home")
            .expect("Couldn't find 'home' in container_view.ui");
        home.set_sensitive(false);

        //activity_pane.set_child_shrink(content_pane.upcast_ref::<Container>(), false);
        //activity_pane.set_child_resize(content_pane.upcast_ref::<Container>(), true);

        let fs = Rc::new(fs);
        let db = Rc::new(RefCell::new(db));


        let drop_target = DropTarget::new(
            gdk::FileList::static_type(),
            gdk::DragAction::COPY,
        );

        let context = glib::MainContext::default();

        drop_target.connect_drop({
            let fs = fs.clone();
            let db = db.clone();
            move |_, value, _x, _y| {
                let Ok(files) = value.get::<gdk::FileList>() else {
                    return false;
                };

                context.spawn_local({
                    let fs = fs.clone();
                    let db = db.clone();
                    async move {
                        println!("Database locked");

                        for file in files.files() {
                            if let Some(path) = file.path() {

                                match write_media(&path, &fs, &mut *db.borrow_mut()).await {
                                    Ok(()) => println!("Successfully wrote media"),
                                    Err(err) => eprintln!("Failed to write media: {}", err),
                                }
                            }
                        }
                    }
                });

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




        stack.push_to_stack(Box::new(HomeView::new(&fs, &db)));


        window.title_bar.icon.set_visible(true);
        window.title_bar.name.set_label(&fs.header().title);
        window.title_bar.name.set_visible(true);


        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            stack,
            fs,
            db,
            popup_manager,
            //sidebar,
            //event_listener
        };

        register_container_stack_actions(&_self);

        _self
    }
}

impl Stackable for ContainerView {

    fn get_name(&self) -> String {
        String::from("container_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
