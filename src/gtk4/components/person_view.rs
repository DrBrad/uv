use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ActionableExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use gtk4::gdk::Texture;
use crate::gtk4::components::image_view::ImageView;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::{Media, MediaType};
use crate::models::person::Person;
use crate::storage::database::container_database::ContainerDatabase;
use crate::storage::filesystem::FileSystem;

pub struct PersonView {
    pub root: gtk4::Box
}

impl PersonView {

    pub fn from_person(person: &Person, fs: &Rc<RefCell<FileSystem>>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/person_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_view.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in card_person.ui");

        let thumbnail = match &person.thumbnail {
            Some(thumbnail) => {
                match fs.borrow().read_file(&format!(".thumbnails/{}", thumbnail)) {
                    Ok(buf) => Self::create_picture(&buf),
                    Err(e) => {
                        eprintln!("{}", e);
                        Self::create_picture(&[])
                    }
                }
            }
            None => Self::create_picture(&[])
        };

        image.set_paintable(thumbnail.paintable().as_ref());

        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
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

impl Stackable for PersonView {

    fn get_name(&self) -> String {
        String::from("person_view")
    }

    fn get_root(&self) -> &Widget {
        self.root.upcast_ref()
    }

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
