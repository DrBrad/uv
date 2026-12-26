use gtk4::prelude::*;
use gtk4::{Box, Builder, Widget};

#[derive(Clone)]
pub struct PopupManager {
    pub layer: Box,
    pub container: Box,
}

impl PopupManager {

    pub fn new(builder: &Builder) -> Self {
        Self {
            layer: builder
                .object("popup_layer")
                .expect("Couldn't find 'popup_layer' in container_view.ui"),

            container: builder
                .object("popup_container")
                .expect("Couldn't find 'popup_container' in container_view.ui"),
        }
    }

    pub fn show(&self, widget: &impl IsA<Widget>) {
        self.clear();

        self.container.append(widget);
        self.layer.set_visible(true);
    }

    pub fn close(&self) {
        self.layer.set_visible(false);
        self.clear();
    }

    pub fn clear(&self) {
        while let Some(child) = self.container.first_child() {
            self.container.remove(&child);
        }
    }

    pub fn is_open(&self) -> bool {
        self.layer.is_visible()
    }
}
