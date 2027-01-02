use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ActionGroupExt;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ActionableExt, ButtonExt, ToVariant, WidgetExt};
use uv_format::FileSystem;
use crate::gtk4::components::utils::image_utils::create_picture;
use crate::models::media::Media;

#[derive(Clone)]
pub struct MediaCard {
    pub root: Button,
    pub image: Picture
}

impl MediaCard {

    pub fn from_person(media: &Media, fs: &FileSystem) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_card.ui");
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in media_card.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in media_card.ui");


        glib::spawn_future_local({
            let fs = fs.clone();
            let image = image.clone();
            let thumbnail = media.first_file.as_ref().unwrap().file.clone();
            async move {
                match fs.read_file(&format!(".thumbnails/{}", thumbnail)).await {
                    Ok(buf) => image.set_paintable(create_picture(&buf).paintable().as_ref()),
                    Err(e) => eprintln!("{}", e)
                }
            }
        });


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

        let dict = VariantDict::new(None);
        dict.insert_value("name", &Variant::from("media_view"));
        dict.insert_value("media", &media.to_variant());
        let params = dict.end();

        root.set_action_target_value(Some(&params));

        Self {
            root,
            image
        }
    }
}
