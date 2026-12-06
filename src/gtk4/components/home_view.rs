use crate::gtk4::components::inter::stackable::Stackable;
use crate::models::media::Media;
use crate::models::person::Person;
use crate::storage::database::container_database::{ContainerDatabase, Page};
use crate::storage::filesystem::FileSystem;
use gtk4::gdk::Texture;
use gtk4::prelude::{BoxExt, ButtonExt, Cast, WidgetExt};
use gtk4::{Builder, Button, CssProvider, FlowBox, Label, Overlay, Picture, ScrolledWindow, Widget, gdk, glib, style_context_add_provider_for_display};
use std::cell::RefCell;
use std::rc::Rc;
use crate::gtk4::components::media_list_item::MediaListItem;
use crate::gtk4::components::person_list_item::PersonListItem;

pub struct HomeView {
    pub root: gtk4::Box,
    pub people_list: gtk4::Box,
    pub people_scroll: ScrolledWindow,
    pub media_grid: FlowBox,
    pub fs: Rc<RefCell<FileSystem>>,
    pub db: Rc<RefCell<ContainerDatabase>>,
}

impl HomeView {
    
    pub fn new(fs: &Rc<RefCell<FileSystem>>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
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
            fs: fs.clone(),
            db: db.clone(),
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
            self.people_list.append(&PersonListItem::from_person(person, &*self.fs.borrow()).root);
        }
    }

    pub fn set_media(&self, page: &Page<Media>) {
        while let Some(child) = self.media_grid.first_child() {
            self.media_grid.remove(&child);
        }

        for item in &page.items {
            self.media_grid.insert(
                &MediaListItem::from_person(item, &*self.fs.borrow()).root,
                -1
            );
        }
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
