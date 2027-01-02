use gio::glib;
use gtk4::gdk::Texture;
use gtk4::Picture;

pub fn create_picture(bytes: &[u8]) -> Picture {
    let picture = Picture::new();

    picture.set_can_shrink(true);
    //picture.set_content_fit(gtk4::ContentFit::Cover);

    let bytes = glib::Bytes::from(bytes);

    if let Ok(texture) = Texture::from_bytes(&bytes) {
        picture.set_paintable(Some(&texture));
    }

    picture
}
