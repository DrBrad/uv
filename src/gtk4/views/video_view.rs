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
use crate::gtk4::views::container_list_item::ContainerListItem;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;

pub struct VideoView {
    pub root: gtk4::Box,
    pub media_container: gtk4::Box,
    pub video_container: gtk4::Box
}

impl VideoView {

    pub fn new(window: &MainWindow) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/video_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/video_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in video_view.ui");



        /*
        let video_player: Video = builder
            .object("video_player")
            .expect("Couldn't find 'video_player' in video_view.ui");
        video_player.set_file(Some(&gio::File::for_path("/Users/brad/Downloads/bunny.mp4")));

        if let Some(stream) = video_player.media_stream() {
            stream.connect_prepared_notify(|stream| {
                println!("Prepared: {}", stream.is_prepared());
                println!("Playing: {}", stream.is_playing());

                if let Some(error) = stream.error() {
                    println!("Error: {}", error);
                }
            });
        }
        */
        let media_container: gtk4::Box = builder
            .object("media_container")
            .expect("Couldn't find 'media_container' in video_view.ui");

        let video_container: gtk4::Box = builder
            .object("video_container")
            .expect("Couldn't find 'video_container' in video_view.ui");

        let title: Label = builder
            .object("title")
            .expect("Couldn't find 'title' in video_view.ui");
        title.set_label("TEST VIDEO");

        gst::init().unwrap();


        // Create GStreamer pipeline
        let pipeline = gst::ElementFactory::make("playbin")
            .build().unwrap();

        // Create GTK4 paintable sink
        let sink = gst::ElementFactory::make("gtk4paintablesink")
            .build().unwrap();

        // Set video output
        pipeline.set_property("video-sink", &sink);

        // Get the paintable
        let paintable = sink.property::<gtk4::gdk::Paintable>("paintable");

        // Create GTK picture
        let picture = Picture::for_paintable(&paintable);

        picture.set_hexpand(true);
        picture.set_vexpand(true);
        picture.set_can_shrink(true);

        video_container.append(&picture);

        // Set video file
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
            media_container,
            video_container,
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
}
