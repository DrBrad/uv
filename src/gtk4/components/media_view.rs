use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use gio::glib::{Variant, VariantDict};
use gstreamer::prelude::{ObjectExt, TagSetterExtManual};
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label, FlowBox, ScrolledWindow, glib, EditableLabel};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ActionableExt, AdjustmentExt, BoxExt, ButtonExt, Cast, EditableExt, MediaStreamExt, StyleContextExt, ToVariant, WidgetExt};
use gstreamer::prelude::ElementExt;
use uv_format::FileSystem;
use crate::gtk4::components::person_card::PersonCard;
use crate::gtk4::components::image_view::ImageView;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::person_new_card::PersonNewCard;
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
                let content_view = match media_type {
                    MediaType::Image => ImageView::from_media(&media, &fs).root,
                    MediaType::Video => VideoView::from_media(&media, &fs).root,
                    MediaType::Set => unimplemented!()
                };

                media_view.prepend(&content_view);

                let adjustment = media_scroll_layout.vadjustment();

                adjustment.connect_page_size_notify({
                    move |adjustment| {
                        let height = (adjustment.page_size() * 0.85).round() as i32;

                        if height <= 0 || content_view.height_request() == height {
                            return;
                        }

                        glib::idle_add_local_once({
                            let content_view = content_view.clone();
                            let media_scroll_layout = media_scroll_layout.clone();
                            move || {
                                content_view.set_height_request(height);

                                content_view.queue_resize();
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

        title.connect_editing_notify({
            let media = media.clone();
            let db = db.clone();

            move |title| {
                if title.is_editing() {
                    return;
                }

                let Some(title) = optional_text(&title.text()) else {
                    return;
                };

                let mut media_input = MediaInput::from(media.clone());
                media_input.title = title;

                let mut db = db.clone();
                let media_id = media.id;

                glib::spawn_future_local(async move {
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
        glib::spawn_future_local({
            let media = media.clone();
            let db = db.clone();
            async move {
                let tag = db.borrow().add_tag("purple").unwrap();
                db.borrow().add_media_tag(media.id, tag).unwrap();

                let category = db.borrow().add_category("vector").unwrap();
                db.borrow().add_media_category(media.id, category).unwrap();

                let people = db.borrow().get_random_people(1).unwrap();
                db.borrow().add_media_person(media.id, people.get(0).unwrap().id).unwrap();

                db.borrow_mut().save().await.unwrap();

                println!("TAGS AND CATEGORIES FINISHED");
            }
        });
        */

        match db.borrow().get_all_media_data(media.id) {
            Ok(Some(media_data)) => {

                let button = Button::with_label("+");
                button.add_css_class("media_tag");
                button.set_action_name(Some("container.popup_open"));

                let dict = VariantDict::new(None);
                dict.insert_value("name", &Variant::from("media_tags_edit_popup"));
                dict.insert_value("media", &media.to_variant());
                let params = dict.end();

                button.set_action_target_value(Some(&params));
                tags.append(&button);

                for tag in media_data.tags {
                    let button = Button::with_label(&format!("#{}", tag.name));

                    button.add_css_class("media_tag");

                    button.connect_clicked(move |_| {
                        println!("Selected tag: {:?}", tag);
                    });

                    tags.append(&button);
                }

                for category in media_data.categories {
                    let button = Button::with_label(&category.name);

                    button.add_css_class("media_category");

                    button.connect_clicked(move |_| {
                        println!("Selected category: {:?}", category);
                    });

                    categories.append(&button);
                }

                people_list.append(&PersonNewCard::new().root);

                for person in &media_data.people {
                    people_list.append(&PersonCard::from_person(person, &fs).root);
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

fn optional_text(text: &str) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}
