use std::path::PathBuf;
use gtk4::{Builder, Image, Label, ListBoxRow};
use gtk4::prelude::{StyleContextExt, WidgetExt};

#[derive(Clone)]
pub struct ContainerListItem {
    pub root: ListBoxRow,
    pub icon: Image,
    pub title: Label,
    pub description: Label
}

impl ContainerListItem {

    pub fn from_path(path: PathBuf) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/container_list_item.ui");
        let root: ListBoxRow = builder
            .object("root")
            .expect("Couldn't find 'root' in container_list_item.ui");

        let icon: Image = builder
            .object("icon")
            .expect("Couldn't find 'icon' in container_list_item.ui");

        //root.style_context().add_class("any");
        //icon.set_resource(Some("/com/uv/rust/res/icons/ic_any.svg"));

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in container_list_item.ui");
        title.set_label(path.file_name().unwrap().to_str().unwrap());

        let description: Label = builder
            .object("description")
            .expect("Couldn't find 'description' in container_list_item.ui");
        description.set_label("[Promiscuous]");

        Self {
            root,
            icon,
            title,
            description
        }
    }
}
