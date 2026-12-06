use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gio::glib;
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use gtk4::gdk::Texture;
use crate::gtk4::components::container_list_item::ContainerListItem;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::Media;
use crate::storage::filesystem::FileSystem;

pub struct ImageView {
    pub root: gtk4::Box,
    pub image: Picture
}

impl ImageView {

    pub fn from_media(media: &Media, fs: &FileSystem) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/image_view.ui");

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in image_view.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in image_view.ui");


        let thumbnail = match fs.read_file(&format!("media/{}", media.file)) {
            Ok(buf) => Self::create_picture(&buf),
            Err(e) => {
                eprintln!("{}", e);
                Self::create_picture(&[])
            }
        };

        image.set_paintable(thumbnail.paintable().as_ref());


        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            image,
            //sidebar,
            //event_listener
        }
    }

    fn create_picture(bytes: &[u8]) -> Picture {
        let picture = Picture::new();

        picture.set_can_shrink(true);
        //picture.set_content_fit(gtk4::ContentFit::Cover);

        let bytes = glib::Bytes::from(bytes);

        if let Ok(texture) = Texture::from_bytes(&bytes) {
            picture.set_paintable(Some(&texture));
        }

        picture
    }
}

impl Stackable for ImageView {

    fn get_name(&self) -> String {
        String::from("image_view")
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
