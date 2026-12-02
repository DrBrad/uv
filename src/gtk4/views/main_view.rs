use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use gio::prelude::ListModelExt;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, Stack, StackPage};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, StyleContextExt, WidgetExt};
use crate::gtk4::views::containers_view::ContainersView;
use crate::gtk4::views::home_view::HomeView;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::views::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::utils::filesystem::FileSystem;

pub struct MainView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    pub stack: Stack,
    pub fs: Rc<RefCell<FileSystem>>,
    pub views: Rc<RefCell<HashMap<String, Box<dyn Stackable>>>>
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

        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            stack,
            fs: Rc::new(RefCell::new(fs)),
            views: Rc::new(RefCell::new(HashMap::new()))
            //sidebar,
            //event_listener
        };

        _self.add_view(Box::new(HomeView::new(&window)));

        _self
    }


    pub fn add_view(&self, view: Box<dyn Stackable>) {
        let name = view.get_name();

        match self.stack.child_by_name(&name) {
            Some(child) => {
                //self.title_bar.back.set_sensitive(true);
                //self.title_bar.next.set_sensitive(false);

                let pages = self.stack.pages();
                for i in (0..pages.n_items()).rev() {
                    let page = pages.item(i).expect("Failed to get page")
                        .downcast::<StackPage>()
                        .expect("Item is not a StackPage");

                    let eq = child.eq(&page.child());
                    let name = page.name().unwrap().to_string();
                    self.views.borrow().get(&name).unwrap().on_destroy();
                    self.stack.remove(&page.child());
                    self.views.borrow_mut().remove(&name);

                    if eq {
                        break;
                    }
                }
            }
            None => {
                if let Some(current) = self.stack.visible_child() {
                    let pages = self.stack.pages();
                    for i in (0..pages.n_items()).rev() {
                        let page = pages.item(i).expect("Failed to get page")
                            .downcast::<StackPage>()
                            .expect("Item is not a StackPage");

                        if current.eq(&page.child()) {
                            //self.title_bar.back.set_sensitive(true);
                            //self.title_bar.next.set_sensitive(false);
                            break;
                        }

                        let name = page.name().unwrap().to_string();
                        self.views.borrow().get(&name).unwrap().on_destroy();
                        self.stack.remove(&page.child());
                        self.views.borrow_mut().remove(&name);
                    }
                }
            }
        }

        self.stack.add_named(view.get_root(), Some(&name));
        self.stack.set_visible_child_name(&name);
        view.on_create();
        self.views.borrow_mut().insert(name, view);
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
