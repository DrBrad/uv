use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use crate::gtk4::components::container_list_item::ContainerListItem;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::Media;

pub struct VideoView {
    pub root: gtk4::Box,
    pub video_player: gtk4::Box
}

impl VideoView {

    pub fn from_media(media: &Media) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/video_view.ui");

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in video_view.ui");

        let video_player: gtk4::Box = builder
            .object("video_player")
            .expect("Couldn't find 'video_player' in video_view.ui");

        gst::init().unwrap();

        let pipeline = gst::ElementFactory::make("playbin")
            .build().unwrap();

        let sink = gst::ElementFactory::make("gtk4paintablesink")
            .build().unwrap();

        pipeline.set_property("video-sink", &sink);

        let paintable = sink.property::<gdk::Paintable>("paintable");

        let picture = Picture::for_paintable(&paintable);

        picture.set_hexpand(true);
        picture.set_vexpand(true);
        picture.set_can_shrink(true);

        video_player.append(&picture);

        let uri = gst::glib::filename_to_uri(
            "/Users/brad/Downloads/bunny.mp4",
            None
        ).unwrap();

        pipeline.set_property("uri", uri);
        match pipeline.set_state(gst::State::Playing) {
            Ok(gst::StateChangeSuccess::Success) => {
                println!("Playback started successfully");
            }
            Ok(gst::StateChangeSuccess::Async) => {
                println!("Playback is starting asynchronously");
            }
            Ok(gst::StateChangeSuccess::NoPreroll) => {
                println!("Pipeline does not require preroll");
            }
            Err(err) => {
                eprintln!("Failed to start playback: {}", err);
            }
        }

        Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            video_player,
            //sidebar,
            //event_listener
        }
    }
}

impl Stackable for VideoView {

    fn get_name(&self) -> String {
        String::from("video_view")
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
