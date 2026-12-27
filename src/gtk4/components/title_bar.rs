use gtk4::{gio, ApplicationWindow, Builder, Button, HeaderBar, Image, Label, Orientation, PackType, PopoverMenuBar, Widget, WindowControls, WindowHandle};
use gtk4::gio::SimpleAction;
use gtk4::prelude::{ActionMapExt, BoxExt, GtkWindowExt, NativeExt, ObjectExt, WidgetExt};

#[derive(Clone)]
pub struct TitleBar {
    pub root: gtk4::Box,
    pub title_bar: gtk4::Box,
    pub back: Button,
    pub next: Button,
    pub icon: Image,
    pub name: Label
    //pub start: Button,
    //pub stop: Button
}

impl TitleBar {

    pub fn new(window: &ApplicationWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/title_bar.ui");

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in title_bar.ui");

        /*
        let header_bar = HeaderBar::new();
        header_bar.set_height_request(40);
        #[cfg(target_os = "macos")]
        header_bar.set_property("use-native-controls", &true);
        header_bar.set_title_widget(Some(&root));
        //header_bar.set_show_title_buttons(false);
        header_bar.show();*/


        let handle = WindowHandle::new();
        handle.set_child(Some(&root));

        #[cfg(target_os = "macos")]
        {
            let window_controls = WindowControls::new(PackType::Start);
            window_controls.set_property("use-native-controls", &true);
            root.insert_child_after(&window_controls, None::<&Widget>);
        }

        #[cfg(target_os = "linux")]
        {
            let window_controls = WindowControls::new(PackType::End);
            root.append(&window_controls);
        }

        #[cfg(any(target_os = "linux", target_os = "windows"))]
        {
            let menubar: PopoverMenuBar = builder
                .object("menubar")
                .expect("Couldn't find 'menubar' in title_bar.ui");

            /*
            let navigation_buttons: gtk4::Box = builder
                .object("navigation_buttons")
                .expect("Couldn't find 'navigation_buttons' in title_bar.ui");

            //.connect_deactivate
            menubar.connect_cursor_notify({
                let navigation_menubar = menubar.clone();
                let navigation_buttons = navigation_buttons.clone();
                move |_| {
                    navigation_menubar.hide();
                    navigation_buttons.show();
                }
            });
            */

            let builder = Builder::from_resource("/com/uv/rust/res/ui/uv_ui.xml");
            let model: gio::MenuModel = builder
                .object("main_window_menu")
                .expect("Couldn't find 'main_window_menu' in uv_ui.xml");
            menubar.set_menu_model(Some(&model));
            menubar.show();
            menubar.hide();

            /*
            let action = SimpleAction::new("menu", None);
            action.connect_activate({
                let navigation_buttons = navigation_buttons.clone();
                move |_, _| {
                    navigation_buttons.hide();
                    menubar.show();
                    //menubar.select_first(true);
                }
            });
            window.add_action(&action);*/
        }


        let title_bar: gtk4::Box = builder
            .object("title_bar")
            .expect("Couldn't find 'title_bar' in title_bar.ui");

        let back: Button = builder
            .object("back")
            .expect("Couldn't find 'back' in title_bar.ui");

        let next: Button = builder
            .object("next")
            .expect("Couldn't find 'next' in title_bar.ui");

        let icon: Image = builder
            .object("icon")
            .expect("Couldn't find 'icon' in title_bar.ui");

        let name: Label = builder
            .object("name")
            .expect("Couldn't find 'name' in title_bar.ui");

        window.set_titlebar(Some(&handle));

        Self {
            root,
            title_bar,
            back,
            next,
            name,
            icon
        }
    }
}
