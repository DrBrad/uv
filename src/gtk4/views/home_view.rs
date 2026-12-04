use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label, Overlay, Image, glib, ScrolledWindow, FlowBox};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, AdjustmentExt, BoxExt, ButtonExt, Cast, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use gtk4::gdk::Texture;
use crate::db::media::Media;
use crate::db::person::Person;
use crate::gtk4::views::container_list_item::ContainerListItem;
use crate::gtk4::views::inter::stackable::Stackable;
use crate::gtk4::windows::main_window::MainWindow;
use crate::utils::container_database::{ContainerDatabase, Page};
use crate::utils::filesystem::FileSystem;

pub struct HomeView {
    pub root: gtk4::Box,
    pub people_list: gtk4::Box,
    pub people_scroll: ScrolledWindow,
    pub media_grid: FlowBox,
    pub fs: Rc<RefCell<FileSystem>>,
    pub db: Rc<RefCell<ContainerDatabase>>,
}

impl HomeView {

    pub fn new(fs: Rc<RefCell<FileSystem>>, db: Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/home_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/home_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in home_view.ui");

        let people_list: gtk4::Box = builder
            .object("people_list")
            .expect("Couldn't find 'people_list' in home_view.ui");

        let people_scroll: ScrolledWindow = builder
            .object("people_scroll")
            .expect("Couldn't find 'people_scroll' in home_view.ui");

        let media_grid: FlowBox = builder
            .object("media_grid")
            .expect("Couldn't find 'media_grid' in home_view.ui");



        let previous: Button =
            builder.object("people_previous")
                .expect("Couldn't find 'people_previous' in home_view.ui");

        let next: Button =
            builder.object("people_next")
                .expect("Couldn't find 'people_next' in home_view.ui");

        /*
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
        */

        let _self = Self {
            //show_title_bar,
            //show_capture_bar: Some(show_capture_bar),
            root,
            people_list,
            people_scroll,
            media_grid,
            fs,
            db,
            //sidebar,
            //event_listener
        };

        match _self.db.borrow().get_random_people(5) {
            Ok(people) => {
                _self.set_people(&people);
            }
            Err(e) => {
                eprintln!("{}", e);
            }
        }

        match _self.db.borrow().get_media_page(0, 50) {
            Ok(page) => {
                _self.set_media(&page);
            }
            Err(e) => {
                eprintln!("{}", e);
            }
        }


        _self
    }




    pub fn set_people(&self, people: &[Person]) {
        while let Some(child) = self.people_list.first_child() {
            self.people_list.remove(&child);
        }

        for person in people {
            self.people_list.append(
                &self.create_person(person)
            );
        }
    }

    pub fn set_media(&self, page: &Page<Media>) {
        while let Some(child) = self.media_grid.first_child() {
            self.media_grid.remove(&child);
        }

        for item in &page.items {
            self.media_grid.insert(
                &self.create_media(item),
                -1
            );
        }
    }

    //MAKE THIS AN XML
    fn create_person(&self, person: &Person) -> Button {
        let button = Button::new();

        button.add_css_class("person-button");
        button.set_size_request(100, -1);

        let layout = gtk4::Box::new(
            gtk4::Orientation::Vertical,
            8
        );

        layout.set_halign(gtk4::Align::Center);




        let picture = match person.thumbnail {
            Some(ref thumbnail) => {
                println!("{}", format!("media/{}", thumbnail));
                match self.fs.borrow().read_file(&format!("media/{}", thumbnail)) {
                    Ok(buf) => {
                        Self::create_picture(&buf)
                    }
                    Err(e) => {
                        eprintln!("{}", e);
                        Self::create_picture(&[])
                    }
                }
            }
            None => Self::create_picture(&[])
        };

        picture.set_size_request(90, 90);
        picture.set_halign(gtk4::Align::Center);
        picture.set_valign(gtk4::Align::Center);
        picture.add_css_class("person-thumbnail");

        let label = Label::new(
            Some(&person.first_name)
        );

        label.set_max_width_chars(12);
        label.set_ellipsize(
            gtk4::pango::EllipsizeMode::End
        );

        layout.append(&picture);
        layout.append(&label);

        button.set_child(Some(&layout));

        let id = person.id;

        button.connect_clicked(move |_| {
            println!("Person selected: {}", id);
        });

        button
    }

    //MAKE THIS AN XML
    fn create_media(&self, media: &Media) -> Button {
        let button = Button::new();

        button.add_css_class("media-button");
        button.set_hexpand(true);

        let overlay = Overlay::new();

        overlay.set_size_request(180, 140);
        overlay.add_css_class("media-thumbnail");


        let picture = match self.fs.borrow().read_file(&format!(".thumbnails/{}", media.file)) {
            Ok(buf) => {
                Self::create_picture(&buf)
            }
            Err(e) => {
                eprintln!("{}", e);
                Self::create_picture(&[])
            }
        };

        overlay.set_child(Some(&picture));

        // Video duration overlay
        /*
        if let Some(duration) = media.duration {
            let text = format!(
                "{:02}:{:02}",
                duration / 60,
                duration % 60
            );

            let indicator = gtk4::Box::new(
                gtk4::Orientation::Horizontal,
                5
            );

            indicator.add_css_class("video-duration");
            indicator.set_halign(gtk4::Align::End);
            indicator.set_valign(gtk4::Align::End);
            indicator.set_margin_end(6);
            indicator.set_margin_bottom(6);

            let icon = Image::from_icon_name(
                "media-playback-start-symbolic"
            );

            let label = Label::new(Some(&text));

            indicator.append(&icon);
            indicator.append(&label);

            overlay.add_overlay(&indicator);
        }
        */

        button.set_child(Some(&overlay));

        let id = media.id;

        button.connect_clicked(move |_| {
            println!("Media selected: {}", id);
        });

        button
    }

    fn create_picture(bytes: &[u8]) -> Picture {
        let picture = Picture::new();

        picture.set_can_shrink(true);
        //picture.set_content_fit(gtk4::ContentFit::Cover);
        picture.set_hexpand(true);
        picture.set_vexpand(true);

        let bytes = glib::Bytes::from(bytes);

        if let Ok(texture) = Texture::from_bytes(&bytes) {
            picture.set_paintable(Some(&texture));
        }

        picture
    }
}

impl Stackable for HomeView {

    fn get_name(&self) -> String {
        String::from("home_view")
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
