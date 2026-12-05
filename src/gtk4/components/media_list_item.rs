use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ActionGroupExt;
use crate::storage::filesystem::FileSystem;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ButtonExt, ToVariant, WidgetExt};
use crate::models::media::Media;

#[derive(Clone)]
pub struct MediaListItem {
    pub root: Button,
    pub image: Picture
}

impl MediaListItem {

    pub fn from_person(media: &Media, fs: &Rc<RefCell<FileSystem>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_list_item.ui");
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in container_list_item.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in container_list_item.ui");

        let indicator: gtk4::Box = builder
            .object("indicator")
            .expect("Couldn't find 'indicator' in container_list_item.ui");

        let duration: Label = builder
            .object("duration")
            .expect("Couldn't find 'duration' in container_list_item.ui");


        let thumbnail = match fs.borrow().read_file(&format!(".thumbnails/{}", media.file)) {
            Ok(buf) => Self::create_picture(&buf),
            Err(e) => {
                eprintln!("{}", e);
                Self::create_picture(&[])
            }
        };

        image.set_paintable(thumbnail.paintable().as_ref());


        /*
        if let Some(seconds) = media.duration {
            duration.set_label(&format!(
                "{:02}:{:02}",
                seconds / 60,
                seconds % 60
            ));

            indicator.set_visible(true);
        }
        */

        let id = media.id;

        /*
        root.connect_clicked({
            let media = media.clone();
            move |button| {
                println!("Media selected: {}", id);
            }
        });
        */


        let mut dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("media_view"));
        dict.insert_value("media", &media.to_variant());
        let params = dict.end();
        //ActionGroupExt::activate_action(&root, "view", Some(&params));

        if let Err(err) = root.activate_action("fs.view", Some(&params)) {
            eprintln!("Failed to activate action: {}", err);
        }

        Self {
            root,
            image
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
