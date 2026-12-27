use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gstreamer::prelude::ObjectExt;
use gstreamer_video::gst;
use gtk4::{gdk, style_context_add_provider_for_display, Builder, Button, CssProvider, Paned, StyleContext, Widget, ListBox, Video, Picture, Label, EditableLabel, Stack};
use gtk4::gio::{SimpleAction, SimpleActionGroup};
use gtk4::glib::property::PropertyGet;
use gtk4::prelude::{ActionMapExt, ActionableExt, BoxExt, ButtonExt, Cast, EditableExt, MediaStreamExt, StyleContextExt, WidgetExt};
use gstreamer::prelude::ElementExt;
use gtk4::gdk::Texture;
use uv_format::FileSystem;
use crate::gtk4::components::image_view::ImageView;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::person_details_view::PersonDetailsView;
use crate::gtk4::components::video_view::VideoView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::models::media::{Media, MediaInput, MediaType};
use crate::models::person::Person;
use crate::storage::database::container_database::ContainerDatabase;

pub struct PersonView {
    pub root: gtk4::Box,
    pub avatar: Picture,
    pub name: Label,
}

impl PersonView {

    pub fn from_person(person: &Person, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_view.ui");

        let provider = CssProvider::new();
        provider.load_from_resource("/com/uv/rust/res/ui/person_view.css");
        style_context_add_provider_for_display(&gdk::Display::default().unwrap(), &provider, gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION);

        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in person_view.ui");

        let avatar: Picture = builder
            .object("avatar")
            .expect("Couldn't find 'avatar' in person_view.ui");

        glib::spawn_future_local({
            let fs = fs.clone();
            let avatar = avatar.clone();
            let avatar_file = person.avatar.clone();
            async move {
                let avatar_file = match &avatar_file {
                    Some(avatar_file) => {
                        match fs.read_file(&format!("avatars/{}", avatar_file)).await {
                            Ok(buf) => Self::create_picture(&buf),
                            Err(e) => {
                                eprintln!("{}", e);
                                Self::create_picture(&[])
                            }
                        }
                    }
                    None => Self::create_picture(&[]),
                };

                avatar.set_paintable(avatar_file.paintable().as_ref());
            }
        });

        let avatar_edit: Button = builder
            .object("avatar_edit")
            .expect("Couldn't find 'avatar_edit' in person_view.ui");
        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("person_avatar_edit_popup"));
        dict.insert_value("person", &person.to_variant());
        let params = dict.end();

        avatar_edit.set_action_target_value(Some(&params));

        let name: Label = builder
            .object("name")
            .expect("Couldn't find 'name' in person_view.ui");

        name.set_label(&format!("{} {}", &person.first_name, person.last_name.clone().unwrap_or_default()));


        /*
        let thumbnail = match &person.thumbnail {
            Some(thumbnail) => {
                match fs.borrow().read_file(&format!(".thumbnails/{}", thumbnail)).await {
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
        */

        let context = glib::MainContext::default();

        context.spawn_local({
            let fs = fs.clone();
            let avatar = avatar.clone();
            let avatar_file = person.avatar.clone();
            async move {
                let avatar_file = match &avatar_file {
                    Some(avatar_file) => {
                        match fs.read_file(&format!("avatar/{}", avatar_file)).await {
                            Ok(buf) => Self::create_picture(&buf),
                            Err(e) => {
                                eprintln!("{}", e);
                                Self::create_picture(&[])
                            }
                        }
                    }
                    None => Self::create_picture(&[]),
                };

                avatar.set_paintable(avatar_file.paintable().as_ref());
            }
        });





        let person_stack: Stack = builder
            .object("person_stack")
            .expect("Couldn't find 'person_stack' in person_view.ui");

        let person_details: gtk4::Box = builder
            .object("person_details")
            .expect("Couldn't find 'person_details' in person_view.ui");
        person_details.append(&PersonDetailsView::from_person(person, db).root);

        let person_media: gtk4::Box = builder
            .object("person_media")
            .expect("Couldn't find 'person_media' in person_view.ui");

        person_stack.connect_visible_child_name_notify(move |stack| {
            match stack.visible_child_name().as_deref() {
                Some("details") => {
                    println!("Details selected");
                }
                Some("media") => {
                    println!("Media selected");
                }
                _ => {}
            }
        });


        Self {
            root,
            avatar,
            name,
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
