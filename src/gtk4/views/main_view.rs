use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ButtonExt, Cast, StyleContextExt, WidgetExt};
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;

pub struct MainView {
    //pub show_capture_bar: Option<Rc<RefCell<dyn Fn(bool)>>>,
    //pub show_title_bar: Box<dyn Fn(bool)>,
    pub root: gtk4::Box,
    pub activity_pane: Paned,
    pub content_pane: Paned,
    //pub sidebar: Rc<RefCell<Option<SidebarView>>>,
    //pub event_listener: Option<RefCell<u32>>
}

impl MainView {

    pub fn new(window: &MainWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/main_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/main_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in main_view.ui");

        let activity_pane: Paned = builder
            .object("activity_pane")
            .expect("Couldn't find 'activity_pane' in main_view.ui");

        let content_pane: Paned = builder
            .object("content_pane")
            .expect("Couldn't find 'content_pane' in main_view.ui");
        //activity_pane.set_child_shrink(content_pane.upcast_ref::<Container>(), false);
        //activity_pane.set_child_resize(content_pane.upcast_ref::<Container>(), true);


        //let sidebar = Rc::new(RefCell::new(None::<SidebarView>));

        let actions = SimpleActionGroup::new();

        root.insert_action_group("dialog", Some(&actions));

        /*
        let action = SimpleAction::new("dismiss", None);
        action.connect_activate({
            let content_pane = content_pane.clone();
            //let sidebar = sidebar.clone();
            move |_, _| {
                //let view = sidebar.borrow().as_ref().map(|view| view.root.clone());

                if let Some(view) = view {
                    content_pane.set_end_child(None::<&Widget>);
                    //content_pane.remove(&view);
                    //*sidebar.borrow_mut() = None;
                }
            }
        });
        actions.add_action(&action);
        //content_pane.append(&packets.root);
        */
         */

        /*
        let event_listener = Some(RefCell::new(register_event("capture_event", {
            let packets = packets.clone();
            let bottom_bar = window.bottom_bar.clone();

            move |event| {
                let event = event.as_any().downcast_ref::<CaptureEvent>().unwrap();
                packets.add(event.get_packet().clone());
                bottom_bar.add_packet();
                Continue
            }
        }, true)));
        */

        /*
        let show_capture_bar = Rc::new(RefCell::new(show_capture_bar(&window, &packets)));

        let action = SimpleAction::new("start", None);
        action.connect_activate({
            let show_capture_bar = show_capture_bar.clone();
            let event_listener = event_listener.as_ref().unwrap().clone();
            let bottom_bar = window.bottom_bar.clone();

            move |_, _| {
                show_capture_bar.borrow()(true);
                bottom_bar.reset_status();
                //resume_event("capture_event", event_listener.borrow().clone());
            }
        });
        window.window.add_action(&action);
        window.title_bar.start.show();

        let action = SimpleAction::new("stop", None);
        action.connect_activate({
            let show_capture_bar = show_capture_bar.clone();
            let event_listener = event_listener.as_ref().unwrap().clone();
            move |_, _| {
                show_capture_bar.borrow()(false);
                //pause_event("capture_event", event_listener.borrow().clone());
            }
        });
        window.window.add_action(&action);
        */

        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            activity_pane,
            content_pane,
            //sidebar,
            //event_listener
        }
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
}
