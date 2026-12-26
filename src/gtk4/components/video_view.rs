use std::cell::RefCell;
use std::error::Error;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use gstreamer_app::{AppSrc, AppSrcCallbacks, AppStreamType};
use uv_format::FileSystem;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::Media;

pub struct VideoView {
    pub root: gtk4::Box,
    pub video_player: gtk4::Box
}

impl VideoView {

    pub fn from_media(media: &Media, fs: &FileSystem) -> Self {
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

        /*
        let uri = gst::glib::filename_to_uri(
            "/Users/brad/Downloads/bunny.mp4",
            None
        ).unwrap();
        */

        /*
        configure_filesystem_source(
            &pipeline,
            &fs,
            &format!("media/{}", media.file),
        ).expect("Failed to configure filesystem source");
        */

        //pipeline.set_property("uri", uri);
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

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}

/*
pub fn configure_filesystem_source(
    pipeline: &gst::Element,
    fs: &FileSystem,
    path: &str,
) -> Result<(), Box<dyn Error>> {
    let size = fs.file_size(path)?;
    let source_size = i64::try_from(size)?;

    let fs = fs.clone();
    let path = path.to_string();

    pipeline.connect("source-setup", false, move |values| {
        let source = values[1]
            .get::<gst::Element>()
            .expect("Failed to get source");

        let Ok(appsrc) = source.downcast::<AppSrc>() else {
            return None;
        };

        let position = Arc::new(Mutex::new(0u64));

        appsrc.set_size(source_size);
        appsrc.set_stream_type(AppStreamType::RandomAccess);
        appsrc.set_format(gst::Format::Bytes);
        appsrc.set_max_bytes(4 * 1024 * 1024);

        appsrc.set_property("block", true);
        appsrc.set_property("is-live", false);

        appsrc.set_callbacks(
            AppSrcCallbacks::builder()
                .need_data({
                    let fs = fs.clone();
                    let path = path.clone();
                    let position = position.clone();

                    move |appsrc, length| {
                        let mut offset = position.lock().unwrap();

                        if *offset >= size {
                            drop(offset);
                            let _ = appsrc.end_of_stream();
                            return;
                        }

                        let remaining = size - *offset;

                        let requested = if length == u32::MAX {
                            1024 * 1024
                        } else {
                            length as u64
                        };

                        let amount = remaining.min(requested) as usize;

                        if amount == 0 {
                            return;
                        }

                        let mut data = vec![0u8; amount];

                        let read = match fs.read_range(
                            &path,
                            *offset,
                            &mut data,
                        ) {
                            Ok(read) => read,
                            Err(err) => {
                                drop(offset);

                                gst::element_error!(
                                    appsrc,
                                    gst::ResourceError::Read,
                                    ("Failed to read encrypted media"),
                                    ["{}", err]
                                );

                                return;
                            }
                        };

                        if read == 0 {
                            drop(offset);
                            let _ = appsrc.end_of_stream();
                            return;
                        }

                        data.truncate(read);

                        let start = *offset;
                        *offset += read as u64;
                        let end = *offset;

                        drop(offset);

                        let mut buffer = gst::Buffer::from_mut_slice(data);

                        if let Some(buffer) = buffer.get_mut() {
                            buffer.set_offset(start);
                            buffer.set_offset_end(end);
                        }

                        let _ = appsrc.push_buffer(buffer);
                    }
                })
                .seek_data({
                    let position = position.clone();

                    move |_appsrc, offset| {
                        if offset > size {
                            return false;
                        }

                        *position.lock().unwrap() = offset;

                        true
                    }
                })
                .build(),
        );

        None
    });

    pipeline.set_property("uri", "appsrc://");

    Ok(())
}*/
