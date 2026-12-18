use std::error::Error;
use std::path::Path;
use gtk4::gdk_pixbuf::{InterpType, Pixbuf};

//pub const THUMBNAIL_HEIGHT: i32 = 240;
//pub const THUMBNAIL_WIDTH: i32 = (THUMBNAIL_HEIGHT * 16 + 4) / 9;


pub fn image_thumbnail(
    path: impl AsRef<Path>,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, Box<dyn Error>> {
    let pixbuf = Pixbuf::from_file(path)?;
    let pixbuf = pixbuf.apply_embedded_orientation()
        .unwrap_or(pixbuf);

    let thumbnail = crop_thumbnail(&pixbuf, width, height)?;

    Ok(thumbnail.save_to_bufferv(
        "jpeg",
        &[("quality", "85")],
    )?)
}

pub fn video_thumbnail(
    path: impl AsRef<Path>,
    width: i32,
    height: i32,
) -> Result<Vec<u8>, Box<dyn Error>> {
    Ok(Vec::new())
}

pub fn crop_thumbnail(
    pixbuf: &Pixbuf,
    width: i32,
    height: i32,
) -> Result<Pixbuf, Box<dyn Error>> {
    let width = pixbuf.width();
    let height = pixbuf.height();

    let (crop_width, crop_height) = if width as i64 * 9 > height as i64 * 16 {
        // Image is too wide.
        ((height as i64 * 16 / 9) as i32, height)
    } else {
        // Image is too tall.
        (width, (width as i64 * 9 / 16) as i32)
    };

    let crop_width = crop_width.max(1);
    let crop_height = crop_height.max(1);

    let x = (width - crop_width) / 2;
    let y = (height - crop_height) / 2;

    let cropped = pixbuf.new_subpixbuf(
        x,
        y,
        crop_width,
        crop_height,
    );

    cropped.scale_simple(
        width,
        height,
        InterpType::Bilinear,
    )
        .ok_or_else(|| "Failed to resize thumbnail".into())
}
