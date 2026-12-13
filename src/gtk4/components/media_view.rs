use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label, FlowBox};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use crate::gtk4::components::image_view::ImageView;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::{Media, MediaType};
use crate::storage::database::container_database::ContainerDatabase;
use crate::storage::filesystem::FileSystem;

pub struct MediaView {
    pub root: gtk4::Box,
    pub title: Label
}

impl MediaView {

    pub fn from_media(media: &Media, fs: &FileSystem, db: &ContainerDatabase) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/media_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in media_view.ui");




        let media_view: gtk4::Box = builder
            .object("media")
            .expect("Couldn't find 'media' in media_view.ui");

        match media.media_type_id {
            Some(media_type) => {
                if media_type.is_video() {
                    media_view.prepend(&VideoView::from_media(&media).root);
                } else {
                    media_view.prepend(&ImageView::from_media(&media, fs).root);
                }
            }
            None => {}
        }

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in media_view.ui");
        title.set_label(&media.title);

        let tags: FlowBox = builder
            .object("tags")
            .expect("Failed to find tags");

        let categories: FlowBox = builder
            .object("categories")
            .expect("Failed to find categories");


        match db.get_all_media_data(media.id) {
            Ok(Some(media)) => {
                for tag in media.tags {
                    let button = Button::with_label(&format!("#{}", tag.name));

                    button.add_css_class("media_tag");

                    button.connect_clicked(move |_| {
                        println!("Selected tag: {:?}", tag);
                    });

                    tags.append(&button);
                }

                for category in media.categories {
                    let button = Button::with_label(&category.name);

                    button.add_css_class("media_category");

                    button.connect_clicked(move |_| {
                        println!("Selected category: {:?}", category);
                    });

                    categories.append(&button);
                }
            }
            Ok(None) => {
            }
            Err(e) => {
            }
        }

        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            title,
            //sidebar,
            //event_listener
        }
    }
}

impl Stackable for MediaView {

    fn get_name(&self) -> String {
        String::from("media_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
