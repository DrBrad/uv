use std::cell::RefCell;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ActionGroupExt;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ActionableExt, ButtonExt, ToVariant, WidgetExt};
use uv_format::FileSystem;
use crate::models::media::Media;

#[derive(Clone)]
pub struct CardMedia {
    pub root: Button,
    pub image: Picture
}

impl CardMedia {

    pub fn from_person(media: &Media, fs: &FileSystem) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/card_media.ui");
        let root: Button = builder
            .object("root")
            .expect("Couldn't find 'root' in card_media.ui");

        let image: Picture = builder
            .object("image")
            .expect("Couldn't find 'image' in card_media.ui");

        let indicator: gtk4::Box = builder
            .object("indicator")
            .expect("Couldn't find 'indicator' in card_media.ui");

        let duration: Label = builder
            .object("duration")
            .expect("Couldn't find 'duration' in card_media.ui");


        glib::spawn_future_local({
            let fs = fs.clone();
            let image = image.clone();
            let thumbnail = media.file.clone();
            async move {
                let thumbnail = match fs.read_file(&format!(".thumbnails/{}", thumbnail)).await {
                    Ok(buf) => Self::create_picture(&buf),
                    Err(e) => {
                        eprintln!("{}", e);
                        Self::create_picture(&[])
                    }
                };

                image.set_paintable(thumbnail.paintable().as_ref());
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
