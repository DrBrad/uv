use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::process::exit;
use std::rc::Rc;
use gtk4::{gdk, style_context_add_provider_for_display, Application, ApplicationWindow, Builder, CssProvider, GestureClick, HeaderBar, Stack, StackPage, StyleContext, Widget};
use gtk4::prelude::{BoxExt, Cast, GestureSingleExt, GtkWindowExt, ListModelExt, ObjectExt, StyleContextExt, WidgetExt};
use crate::gtk4::actions::window_actions::{register_stack_actions, register_window_actions};
//use crate::gtk4::actions::window_actions::{register_stack_actions, register_window_actions};
use crate::gtk4::views::bottom_bar::BottomBar;
use crate::gtk4::views::containers_view::ContainersView;
use crate::gtk4::views::inter::stack::Stacks;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::views::main_view::MainView;
//use crate::gtk4::views::main_view::MainView;
use crate::gtk4::views::notification_view::{NotificationTypes, NotificationView};
use crate::gtk4::views::title_bar::TitleBar;
use crate::gtk4::views::video_view::VideoView;
use crate::utils::filesystem::FileSystem;

#[derive(Clone)]
pub struct MainWindow {
    pub window: ApplicationWindow,
    pub title_bar: TitleBar,
    pub stack: Stack,
    pub notifications: gtk4::Box,
    pub bottom_bar: BottomBar,
    pub views: Rc<RefCell<HashMap<String, Box<dyn Stackable>>>>
}

impl MainWindow {

    pub fn new(app: &Application) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/window.ui");

        let window: ApplicationWindow = builder
            .object("main_window")
            .expect("Failed to get the 'main_window' from window.ui");

        window.set_application(Some(app));
        window.connect_destroy(|_| exit(0));
        //window.set_decorated(false);
        //window.set_border_width(1);

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/window.css");

        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        /*
        let (width, height) = window.default_size();

        let hints = Geometry::new(
            width,
            height,
            -1,
            -1,
            0,
            0,
            0,
            0,
            0.0,
            0.0,
            gdk::Gravity::NorthWest);
        window.set_geometry_hints(None::<&gtk::Widget>, Some(&hints), WindowHints::MIN_SIZE);
        */

        #[cfg(profile = "nightly")]
        window.style_context().add_class("nightly");

        #[cfg(profile = "release")]
        window.style_context().add_class("release");

        //window.set_icon_from_file("res/icons/ic_launcher.svg").expect("Failed to load icon");

        let title_bar = TitleBar::new(&window);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Failed to get the 'root' from window.ui");

        //window_content.add(&create_alertbar());



        //FULL SCREEN MAC PATCH...
        window.connect_fullscreened_notify({
            let root = root.clone();
            let title_bar = title_bar.clone();
            move |window| {
                if window.is_fullscreen() {
                    title_bar.root.remove(&title_bar.title_bar);
                    root.insert_child_after(&title_bar.title_bar, None::<&Widget>);
                    return;
                }

                root.remove(&title_bar.title_bar);
                title_bar.root.append(&title_bar.title_bar);
            }
        });


        let stack: Stack = builder
            .object("stack")
            .expect("Failed to get the 'stack' from window.ui");

        let views: Rc<RefCell<HashMap<String, Box<dyn Stackable>>>> = Rc::new(RefCell::new(HashMap::new()));

        /*
        stack.connect_visible_child_name_notify({
            let views = views.clone();
            let mut previous = RefCell::new(String::new());
            move |stack| {
                let current = stack.visible_child_name().unwrap_or_default().to_string();

                if previous.borrow().is_empty() {
                    *previous.borrow_mut() = current;
                    return;
                }

                views.borrow().get(&*previous.borrow()).unwrap().on_pause();

                if views.borrow().contains_key(&current) {
                    views.borrow().get(&current).unwrap().on_resume();
                }

                *previous.borrow_mut() = current;
            }
        });
        */

        let notifications: gtk4::Box = builder
            .object("notifications")
            .expect("Failed to get the 'notifications' from window.ui");

        let bottom_bar = BottomBar::new();
        root.append(&bottom_bar.root);

        window.set_focusable(true);
        window.set_can_focus(true);
        window.set_receives_default(true);

        let gesture = GestureClick::builder().button(0).build();

        gesture.connect_pressed({
            let window = window.clone();
            move |gesture, button, _, _| {
                match gesture.current_button() {
                    8 => window.activate_action("win.back", None).unwrap(),
                    9 => window.activate_action("win.next", None).unwrap(),
                    _ => {}
                }
            }
        });
        window.add_controller(gesture);

        let _self = Self {
            window,
            title_bar,
            stack,
            notifications,
            bottom_bar,
            views
        };

        _self.stack.push_to_stack(Box::new(ContainersView::new(&_self)));
        //_self.stack.push_to_stack(Box::new(ContainersView::new(&_self)));
        //_self.stack.push_to_stack(Box::new(MainView::from_container(&_self, FileSystem::open("./containers/test.uv", "password").unwrap())));
        //_self.stack.push_to_stack(Box::new(VideoView::new(&_self)));

        register_window_actions(&_self);
        register_stack_actions(&_self);

        _self.window.show();

        _self
    }
/*
    pub fn push_to_stack(&self, view: Box<dyn Stackable>) {
        let name = view.get_name();

        let existing = self.stack.child_by_name(&name);
        let target = existing.clone()
            .or_else(|| self.stack.visible_child());

        if let Some(target) = target {
            let pages = self.stack.pages();

            while pages.n_items() > 0 {
                let page = pages.item(pages.n_items() - 1)
                    .expect("Failed to get page")
                    .downcast::<StackPage>()
                    .expect("Item is not a StackPage");

                let child = page.child();
                let matched = target.eq(&child);

                if matched && existing.is_none() {
                    break;
                }

                let name = page.name().unwrap().to_string();

                self.stack.remove(&child);

                let removed = self.views.borrow_mut().remove(&name);

                if let Some(removed) = removed {
                    removed.on_destroy();
                }

                if matched {
                    break;
                }
            }
        }

        let root = view.get_root().clone();

        view.on_create();

        self.views.borrow_mut().insert(name.clone(), view);

        self.stack.add_named(&root, Some(&name));
        self.stack.set_visible_child_name(&name);

        self.title_bar.back.set_sensitive(
            self.stack.pages().n_items() > 1
        );

        self.title_bar.next.set_sensitive(false);
    }

    pub fn pop_stack(&self) {
        let pages = self.stack.pages();
        let count = pages.n_items();

        if count <= 1 {
            return;
        }

        let page = pages.item(count - 1)
            .expect("Failed to get page")
            .downcast::<StackPage>()
            .expect("Item is not a StackPage");

        if let Some(current) = self.stack.visible_child() {
            if current.eq(&page.child()) {
                let previous = pages.item(count - 2)
                    .expect("Failed to get previous page")
                    .downcast::<StackPage>()
                    .expect("Item is not a StackPage");

                self.stack.set_visible_child(&previous.child());
            }
        }

        if count <= 1 {
            return;
        }

        let page = pages.item(count - 1)
            .expect("Failed to get page")
            .downcast::<StackPage>()
            .expect("Item is not a StackPage");

        let name = page.name().unwrap().to_string();
        self.views.borrow().get(&name).unwrap().on_destroy();
        self.views.borrow_mut().remove(&name);
        self.stack.remove(&page.child());
    }
*/
    pub fn notify(&self, _type: NotificationTypes, title: &str, description: &str) {
        self.notifications.append(&NotificationView::new(_type, title, description).root);
    }
}



