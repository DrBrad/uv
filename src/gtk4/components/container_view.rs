use crate::gtk4::components::home_view::HomeView;
use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::container::write_media;
use crate::storage::database::container_database::ContainerDatabase;
use gtk4::prelude::{Cast, StaticType, WidgetExt};
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, DropTarget, Stack, Widget, glib};
use std::cell::RefCell;
use std::rc::Rc;
use uv_format::FileSystem;
use crate::gtk4::actions::container_actions::register_container_actions;
use crate::gtk4::components::inter::event_manager::EventManager;
use crate::gtk4::components::inter::popup_manager::PopupManager;

#[derive(Clone)]
pub struct ContainerView {
    pub root: gtk4::Box,
    pub stack: Stack,
    pub fs: Rc<FileSystem>,
    pub db: Rc<RefCell<ContainerDatabase>>,
    pub popup_manager: PopupManager,
    //pub event_manager: EventManager,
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






        //let event_manager = EventManager::new();
        stack.push_to_stack(Box::new(HomeView::new(&fs, &db)));


        window.title_bar.icon.set_visible(true);
        window.title_bar.name.set_label(&fs.header().title);
        window.title_bar.name.set_visible(true);


        let _self = Self {
            root,
            stack,
            fs,
            db,
            popup_manager,
            //event_manager,
        };

        register_container_actions(&_self);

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
