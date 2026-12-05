use gio::glib;
use crate::storage::filesystem::FileSystem;
use gtk4::{Builder, Button, Image, Label, ListBoxRow, Picture};
use gtk4::gdk::Texture;
use gtk4::prelude::{ButtonExt, WidgetExt};
use crate::models::media::Media;

#[derive(Clone)]
pub struct MediaListItem {
    pub root: Button,
    pub image: Picture
}

impl MediaListItem {

    pub fn from_person(media: &Media, fs: &FileSystem) -> Self {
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


        match fs.read_file(&format!(".thumbnails/{}", media.file)) {
            Ok(buf) => {
                let thumbnail = Self::create_picture(&buf);
                image.set_paintable(thumbnail.paintable().as_ref());
            }
            Err(e) => {
                eprintln!("{}", e);
            }
        }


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

        root.connect_clicked(move |_| {
            println!("Media selected: {}", id);
        });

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
