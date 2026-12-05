use gtk4::prelude::{GtkWindowExt, WidgetExt};
use gtk4::Window;
use crate::storage::filesystem::FileSystem;

#[derive(Clone)]
pub struct ImageWindow {
    pub window: Window
}

impl ImageWindow {

    pub fn from_filesystem(path: &str, fs: &FileSystem) -> Self {
        let window = Window::new();
        window.set_title(Some("UV"));
        window.set_default_size(1200, 700);

        //let view = PacketPlaygroundView::new();

        //window.set_child(Some(&view.root));
        window.show();

        Self {
            window
        }
    }
}
