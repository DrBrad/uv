use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label, FlowBox, ScrolledWindow, glib, EditableLabel};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, AdjustmentExt, BoxExt, ButtonExt, Cast, EditableExt, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use uv_format::FileSystem;
use crate::gtk4::components::card_person::CardPerson;
use crate::gtk4::components::image_view::ImageView;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::{Media, MediaInput, MediaType};
use crate::storage::database::container_database::ContainerDatabase;

pub struct MediaView {
    pub root: gtk4::Box,
    pub title: EditableLabel,
    pub people_list: gtk4::Box,
    pub people_scroll: ScrolledWindow,
}

impl MediaView {

    pub fn from_media(media: &Media, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/media_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in media_view.ui");



        let media_scroll_layout: ScrolledWindow = builder
            .object("media_scroll_layout")
            .expect("Couldn't find 'media_scroll_layout' in media_view.ui");

        let media_view: gtk4::Box = builder
            .object("media")
            .expect("Couldn't find 'media' in media_view.ui");

        match media.media_type_id {
            Some(media_type) => {
                let media_view = if media_type.is_video() {
                    let video_view = VideoView::from_media(&media, &fs).root;
                    media_view.prepend(&video_view);
                    video_view

                } else {
                    let image_view = ImageView::from_media(&media, &fs).root;
                    media_view.prepend(&image_view);
                    image_view
                };

                let adjustment = media_scroll_layout.vadjustment();

                adjustment.connect_page_size_notify({
                    move |adjustment| {
                        let height = (adjustment.page_size() * 0.85).round() as i32;

                        if height <= 0 || media_view.height_request() == height {
                            return;
                        }

                        glib::idle_add_local_once({
                            let media_view = media_view.clone();
                            let media_scroll_layout = media_scroll_layout.clone();
                            move || {
                                media_view.set_height_request(height);

                                media_view.queue_resize();
                                media_scroll_layout.queue_resize();
                            }
                        });
                    }
                });
            }
            None => {}
        }

        let title: EditableLabel = builder
            .object("title")
            .expect("Couldn't find 'title' in media_view.ui");
        title.set_text(&media.title);

        let context = glib::MainContext::default();

        title.connect_editing_notify({
            let media = media.clone();
            let db = db.clone();

            move |title| {
                if title.is_editing() {
                    return;
                }

                let mut media_input = MediaInput::from(&media);
                media_input.title = title.text().to_string();

                let mut db = db.clone();
                let media_id = media.id;

                context.spawn_local(async move {
                    if let Err(e) = db.borrow().update_media(media_id, &media_input) {
                        eprintln!("Failed to update database: {}", e);
                        return;
                    }

                    if let Err(e) = db.borrow_mut().save().await {
                        eprintln!("Unable to save database: {}", e);
                    }
                });
            }
        });

        let tags: FlowBox = builder
            .object("tags")
            .expect("Failed to find tags");

        let categories: FlowBox = builder
            .object("categories")
            .expect("Failed to find categories");


        let people_list: gtk4::Box = builder
            .object("people_list")
            .expect("Couldn't find 'people_list' in home_view.ui");

        let people_scroll: ScrolledWindow = builder
            .object("people_scroll")
            .expect("Couldn't find 'people_scroll' in home_view.ui");

        let previous: Button =
            builder.object("people_previous")
                .expect("Couldn't find 'people_previous' in home_view.ui");

        let next: Button =
            builder.object("people_next")
                .expect("Couldn't find 'people_next' in home_view.ui");

        previous.connect_clicked({
            let scroll = people_scroll.clone();

            move |_| {
                let adj = scroll.hadjustment();

                adj.set_value(
                    (adj.value() - adj.page_size())
                        .max(adj.lower())
                );
            }
        });

        next.connect_clicked({
            let scroll = people_scroll.clone();

            move |_| {
                let adj = scroll.hadjustment();

                adj.set_value(
                    (adj.value() + adj.page_size())
                        .min(
                            (adj.upper() - adj.page_size())
                                .max(adj.lower())
                        )
                );
            }
        });
        /*
        let tag = db.add_tag("purple").unwrap();
        db.add_media_tag(media.id, tag);

        let category = db.add_category("vector").unwrap();
        db.add_media_category(media.id, category);

        let people = db.get_random_people(1).unwrap();
        db.add_media_person(media.id, people.get(0).unwrap().id);

        db.save();
        */

        match db.borrow().get_all_media_data(media.id) {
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

                while let Some(child) = people_list.first_child() {
                    people_list.remove(&child);
                }

                for person in &media.people {
                    people_list.append(&CardPerson::from_person(person, &fs).root);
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
            people_list,
            people_scroll,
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
