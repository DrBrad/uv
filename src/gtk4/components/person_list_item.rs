use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use crate::storage::filesystem::FileSystem;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ButtonExt, WidgetExt};
use crate::models::person::Person;

#[derive(Clone)]
pub struct PersonListItem {
    pub root: Button,
    pub image: Picture,
    pub name: Label
}

impl PersonListItem {

    pub fn from_person(person: &Person, fs: &Rc<RefCell<FileSystem>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/person_list_item.ui");
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in container_list_item.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in container_list_item.ui");

        let name: Label = builder
            .object("name")
            .expect("Couldn't find 'name' in container_list_item.ui");

        name.set_label(&person.first_name);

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

        let id = person.id;

        root.connect_clicked(move |_| {
            println!("Person selected: {}", id);
        });

        Self {
            root,
            image,
            name
        }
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
