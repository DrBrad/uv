use gtk4::{gdk_pixbuf::Pixbuf, prelude::*, DrawingArea, GestureDrag, Scale, EventControllerScroll, EventControllerScrollFlags, glib};

use std::cell::RefCell;
use std::rc::Rc;
use gtk4::gdk_pixbuf::InterpType;

struct AvatarState {
    image: Pixbuf,
    zoom: f64,
    x: f64,
    y: f64,
    drag_x: f64,
    drag_y: f64,
}

impl AvatarState {
    fn scale(&self, size: f64) -> f64 {
        let width = self.image.width() as f64;
        let height = self.image.height() as f64;

        (size / width).max(size / height) * self.zoom
    }

    fn clamp(&mut self, size: f64) {
        let scale = self.scale(size);

        let width = self.image.width() as f64 * scale;
        let height = self.image.height() as f64 * scale;

        let max_x = ((width - size) / 2.0).max(0.0);
        let max_y = ((height - size) / 2.0).max(0.0);

        self.x = self.x.clamp(-max_x, max_x);
        self.y = self.y.clamp(-max_y, max_y);
    }
}

#[derive(Clone)]
pub struct AvatarEditor {
    state: Rc<RefCell<AvatarState>>,
    pub area: DrawingArea,
}

impl AvatarEditor {
    pub fn new(
        area: &DrawingArea,
        zoom: &Scale,
        image: Pixbuf,
    ) -> Self {
        let state = Rc::new(RefCell::new(AvatarState {
            image,
            zoom: 1.0,
            x: 0.0,
            y: 0.0,
            drag_x: 0.0,
            drag_y: 0.0,
        }));

        area.set_draw_func({
            let state = state.clone();

            move |_, cr, width, height| {
                let size = width.min(height) as f64;

                if size <= 0.0 {
                    return;
                }

                let mut state = state.borrow_mut();
                state.clamp(size);

                let cx = width as f64 / 2.0;
                let cy = height as f64 / 2.0;

                let scale = state.scale(size);

                let image_width =
                    state.image.width() as f64 * scale;

                let image_height =
                    state.image.height() as f64 * scale;

                let x = cx - image_width / 2.0 + state.x;
                let y = cy - image_height / 2.0 + state.y;

                // Circular clipping region.
                cr.save().unwrap();

                cr.arc(
                    cx,
                    cy,
                    size / 2.0,
                    0.0,
                    std::f64::consts::TAU,
                );

                cr.clip();

                // Draw image without distorting it.
                cr.translate(x, y);
                cr.scale(scale, scale);

                cr.set_source_pixbuf(&state.image, 0.0, 0.0);
                cr.paint().unwrap();

                cr.restore().unwrap();
            }
        });

        // Handle dragging.
        let drag = GestureDrag::new();

        drag.connect_drag_begin({
            let state = state.clone();

            move |_, _, _| {
                let mut state = state.borrow_mut();

                state.drag_x = state.x;
                state.drag_y = state.y;
            }
        });

        drag.connect_drag_update({
            let state = state.clone();
            let area = area.downgrade();

            move |_, offset_x, offset_y| {
                let Some(area) = area.upgrade() else {
                    return;
                };

                let mut state = state.borrow_mut();

                state.x = state.drag_x + offset_x;
                state.y = state.drag_y + offset_y;

                state.clamp(
                    area.width().min(area.height()) as f64
                );

                area.queue_draw();
            }
        });

        area.add_controller(drag);

        // Handle zooming.
        zoom.connect_value_changed({
            let state = state.clone();
            let area = area.downgrade();

            move |zoom| {
                let Some(area) = area.upgrade() else {
                    return;
                };

                let mut state = state.borrow_mut();

                let ratio = zoom.value() / state.zoom;

                state.x *= ratio;
                state.y *= ratio;
                state.zoom = zoom.value();

                state.clamp(
                    area.width().min(area.height()) as f64
                );

                area.queue_draw();
            }
        });

        // Handle mouse wheel zooming.
        let scroll = gtk4::EventControllerScroll::new(
            gtk4::EventControllerScrollFlags::VERTICAL,
        );

        scroll.connect_scroll({
            let state = state.clone();
            let area = area.downgrade();
            let zoom = zoom.downgrade();

            move |_, _, dy| {
                let Some(area) = area.upgrade() else {
                    return glib::Propagation::Proceed;
                };

                let factor = if dy < 0.0 {
                    1.1
                } else {
                    0.9
                };

                let mut state = state.borrow_mut();

                let new_zoom = (state.zoom * factor)
                    .clamp(1.0, 5.0);

                let ratio = new_zoom / state.zoom;

                state.x *= ratio;
                state.y *= ratio;
                state.zoom = new_zoom;

                state.clamp(
                    area.width().min(area.height()) as f64
                );

                area.queue_draw();

                drop(state);

                // Keep the slider synchronized.
                if let Some(zoom) = zoom.upgrade() {
                    zoom.set_value(new_zoom);
                }

                glib::Propagation::Stop
            }
        });

        area.add_controller(scroll);

        Self {
            state,
            area: area.clone(),
        }
    }

    pub fn crop(&self, output_size: i32) -> Pixbuf {
        assert!(output_size > 0);

        let state = self.state.borrow();

        let size = self.area.width()
            .min(self.area.height()) as f64;

        assert!(size > 0.0, "Avatar editor is not allocated");

        let scale = state.scale(size);

        let crop_size = size / scale;

        let x = (
            state.image.width() as f64 / 2.0
                - crop_size / 2.0
                - state.x / scale
        ).round() as i32;

        let y = (
            state.image.height() as f64 / 2.0
                - crop_size / 2.0
                - state.y / scale
        ).round() as i32;

        let crop_size = (crop_size.round() as i32)
            .max(1)
            .min(state.image.width())
            .min(state.image.height());

        let x = x.clamp(
            0,
            state.image.width() - crop_size,
        );

        let y = y.clamp(
            0,
            state.image.height() - crop_size,
        );

        state.image
            .new_subpixbuf(x, y, crop_size, crop_size)
            .scale_simple(
                output_size,
                output_size,
                InterpType::Bilinear,
            )
            .unwrap()
    }
}
