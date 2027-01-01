use crate::gtk4::components::inter::stackable::Stackable;
use crate::models::media::{Media, MediaInput, MediaType};
use crate::models::person::Person;
use crate::storage::database::container_database::{ContainerDatabase, Page};
use gio::prelude::FileExt;
use gtk4::gdk::Texture;
use gtk4::prelude::{AdjustmentExt, BoxExt, ButtonExt, Cast, StaticType, WidgetExt, WidgetExtManual};
use gtk4::{Builder, Button, CssProvider, FlowBox, Label, Overlay, Picture, ScrolledWindow, Widget, gdk, glib, style_context_add_provider_for_display, DropTarget};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::{Arc, Mutex, RwLock};
use uv_format::FileSystem;
use crate::gtk4::components::inter::event_manager::ContainerEvent;
use crate::gtk4::components::media_card::MediaCard;
use crate::gtk4::components::person_card::PersonCard;
use crate::gtk4::components::person_new_card::PersonNewCard;
use crate::storage::container::write_file;

pub struct HomeView {
    pub root: gtk4::Box,
    pub people_list: gtk4::Box,
    pub people_scroll: ScrolledWindow,
    pub media_grid: FlowBox,
    pub fs: Rc<FileSystem>,
    pub db: Rc<RefCell<ContainerDatabase>>,
}

impl HomeView {
    
    pub fn new(fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/home_view.ui");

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

        people_list.append(&PersonNewCard::new().root);

        match db.borrow().get_random_people(5) {
            Ok(people) => {
                /*
                while let Some(child) = people_list.first_child() {
                    people_list.remove(&child);
                }
                */

                for person in &people {
                    people_list.append(&PersonCard::from_person(person, &fs).root);
                }
            }
            Err(e) => {
                eprintln!("{}", e);
            }
        }

        match db.borrow().get_media_page(0, 50) {
            Ok(page) => {
                /*
                while let Some(child) = media_grid.first_child() {
                    media_grid.remove(&child);
                }
                */

                for item in &page.items {
                    media_grid.insert(
                        &MediaCard::from_person(item, &fs).root,
                        -1
                    );
                }
            }
            Err(e) => {
                eprintln!("{}", e);
            }
        }

        /*
        events.subscribe({
            let cards = Rc::downgrade(&people_view.cards);

            move |event| {
                let Some(cards) = cards.upgrade() else {
                    return;
                };

                match event {
                    ContainerEvent::PersonUpdated(id) => {
                        if let Some(card) = cards.borrow().get(id) {
                            card.refresh();
                        }
                    }

                    _ => {}
                }
            }
        });
        */


        let drop_target = DropTarget::new(
            gdk::FileList::static_type(),
            gdk::DragAction::COPY,
        );

        drop_target.connect_drop({
            let fs = fs.clone();
            let db = db.clone();
            move |_, value, _x, _y| {
                let Ok(files) = value.get::<gdk::FileList>() else {
                    return false;
                };


                println!("{:?}", files);

                glib::spawn_future_local({
                    let fs = fs.clone();
                    let db = db.clone();
                    async move {
                        println!("Database locked");

                        for file in files.files() {

                            if let Some(path) = file.path() {

                                let Ok(file_id) = write_file(&path, &fs, &mut *db.borrow_mut()).await else {
                                    eprintln!("Failed to write file to database");
                                    return;
                                };

                                if let Err(e) = db.borrow().add_media(&MediaInput {
                                    title: String::from("test"),
                                    file_id: vec![file_id],
                                    media_type_id: Some(MediaType::Image),
                                }) {
                                    eprintln!("Failed to add media to database: {}", e);
                                    return;
                                }
                                println!("Wrote media");

                                if let Err(e) = db.borrow_mut().save().await {
                                    eprintln!("Unable to save database: {}", e);
                                }

                                println!("Saved media into db");

                            }

                            break;
                        }


                        /*
                        for file in files.files() {
                            if let Some(path) = file.path() {

                                match write_media(&path, &fs, &mut *db.borrow_mut()).await {
                                    Ok(()) => println!("Successfully wrote media"),
                                    Err(err) => eprintln!("Failed to write media: {}", err),
                                }
                            }
                        }
                        */
                    }
                });

                true
            }
        });

        drop_target.connect_enter({
            let root = root.clone();

            move |_, _, _| {
                root.add_css_class("drag-active");
                gdk::DragAction::COPY
            }
        });

        drop_target.connect_leave({
            let root = root.clone();

            move |_| {
                root.remove_css_class("drag-active");
            }
        });

        root.add_controller(drop_target);

        Self {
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

    fn upcast(self) -> Box<dyn Stackable> {
        Box::new(self)
    }
}
