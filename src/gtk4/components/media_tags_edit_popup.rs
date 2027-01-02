use std::cell::RefCell;
use std::fs;
use std::rc::Rc;
use gio::glib;
use gio::glib::{Variant, VariantDict};
use gio::prelude::ToVariant;
use gtk4::{style_context_add_provider_for_display, Builder, Button, CssProvider, DrawingArea, Image, Label, ListBoxRow, Picture, Scale, gdk, Entry, ListBox, FlowBox};
use gtk4::gdk::Texture;
use gtk4::gdk_pixbuf::PixbufLoader;
use gtk4::prelude::{ActionableExt, ButtonExt, EditableExt, PixbufLoaderExt, WidgetExt, ListBoxRowExt, EntryExt};
use uv_format::FileSystem;
use crate::gtk4::actions::person_avatar_edit_actions::register_person_avatar_edit_actions;
use crate::gtk4::components::inter::avatar_editor::AvatarEditor;
use crate::models::media::Media;
use crate::models::person::Person;
use crate::models::tag::Tag;
use crate::storage::database::container_database::ContainerDatabase;

#[derive(Clone)]
pub struct MediaTagsEditPopup {
    pub root: gtk4::Box,
}

impl MediaTagsEditPopup {

    pub fn from_media(media: &Media, fs: &Rc<FileSystem>, db: &Rc<RefCell<ContainerDatabase>>) -> Self {
        let builder = Builder::from_resource("/com/uv/rust/res/ui/media_tags_edit_popup.ui");
        
        let root: gtk4::Box = builder
            .object("root")
            .expect("Couldn't find 'root' in media_tags_edit_popup.ui");


        let search: Entry = builder
            .object("form_search")
            .expect("Couldn't find 'form_search' in media_tags_edit_popup.ui");

        let results: ListBox = builder
            .object("media_tags_results")
            .expect("Couldn't find 'media_tags_results' in media_tags_edit_popup.ui");

        let selected: FlowBox = builder
            .object("media_tags_selected")
            .expect("Couldn't find 'media_tags_selected' in media_tags_edit_popup.ui");

        // Tags currently selected for this media.
        let selected_tags: Rc<RefCell<Vec<Tag>>> =
            Rc::new(RefCell::new(Vec::new()));

        // Current search results.
        let search_results: Rc<RefCell<Vec<Tag>>> =
            Rc::new(RefCell::new(Vec::new()));

        // ------------------------------------
        // Add a tag to selected tags
        // ------------------------------------

        let add_tag = {
            let selected_tags = selected_tags.clone();
            let selected = selected.clone();

            Rc::new(move |tag: Tag| {

                {
                    let mut tags = selected_tags.borrow_mut();

                    // Prevent duplicates.
                    if tags.iter().any(|t| t.id == tag.id) {
                        return;
                    }

                    tags.push(tag.clone());
                }

                // Rebuild selected tag chips.
                while let Some(child) = selected.first_child() {
                    selected.remove(&child);
                }

                for tag in selected_tags.borrow().iter() {

                    let chip = Button::with_label(
                        &format!("{} ×", tag.name)
                    );

                    chip.add_css_class("tag_chip");

                    let tag_id = tag.id;
                    let selected_tags = selected_tags.clone();
                    let selected_flow = selected.clone();

                    chip.connect_clicked(move |_| {
                        selected_tags
                            .borrow_mut()
                            .retain(|t| t.id != tag_id);

                        while let Some(child) = selected_flow.first_child() {
                            selected_flow.remove(&child);
                        }

                        for tag in selected_tags.borrow().iter() {
                            let chip = Button::with_label(
                                &format!("{} ×", tag.name)
                            );

                            selected_flow.append(&chip);
                        }
                    });

                    selected.append(&chip);
                }
            })
        };

        // ------------------------------------
        // Search tags
        // ------------------------------------

        {
            let db = db.clone();
            let results = results.clone();
            let search_results = search_results.clone();
            let selected_tags = selected_tags.clone();
            let add_tag = add_tag.clone();

            search.connect_changed(move |entry| {
                let query = entry.text().trim().to_string();

                while let Some(child) = results.first_child() {
                    results.remove(&child);
                }

                search_results.borrow_mut().clear();

                if query.is_empty() {
                    return;
                }

                let matching_tags = {
                    let db = db.borrow();
                    db.search_tags(&query, 10)
                };

                let matching_tags = match matching_tags {
                    Ok(tags) => tags,
                    Err(err) => {
                        eprintln!("Tag search failed: {err}");
                        return;
                    }
                };

                let matching_tags: Vec<Tag> = matching_tags
                    .into_iter()
                    .filter(|tag| {
                        !selected_tags
                            .borrow()
                            .iter()
                            .any(|selected| selected.id == tag.id)
                    })
                    .collect();

                *search_results.borrow_mut() = matching_tags.clone();

                // Existing tag results.
                for tag in matching_tags.iter() {
                    let button = Button::with_label(&tag.name);

                    button.set_halign(gtk4::Align::Fill);
                    button.set_hexpand(true);

                    let tag = tag.clone();
                    let add_tag = add_tag.clone();

                    button.connect_clicked(move |_| {
                        add_tag(tag.clone());
                    });

                    let row = ListBoxRow::new();
                    row.set_child(Some(&button));

                    results.append(&row);
                }

                // Check for an exact existing match.
                let exact_match = matching_tags.iter().any(|tag| {
                    tag.name.eq_ignore_ascii_case(&query)
                });

                // Offer creation when no exact match exists.
                if !exact_match {
                    let button = Button::with_label(
                        &format!("+ Add new tag: {}", query)
                    );

                    button.set_halign(gtk4::Align::Fill);
                    button.set_hexpand(true);

                    let db = db.clone();
                    let add_tag = add_tag.clone();
                    let query = query.clone();

                    button.connect_clicked(move |_| {
                        match db.borrow().add_tag(&query) {
                            Ok(id) => {
                                add_tag(Tag {
                                    id,
                                    name: query.to_string(),
                                });
                            }
                            Err(err) => {
                                eprintln!("Failed to create tag: {err}");
                            }
                        }
                    });

                    let row = ListBoxRow::new();
                    row.set_child(Some(&button));

                    results.append(&row);
                }
            });
        }

        // ------------------------------------
        // Press Enter to add first result
        // ------------------------------------

        {
            let search_results = search_results.clone();
            let selected_tags = selected_tags.clone();
            let add_tag = add_tag.clone();
            let db = db.clone();

            search.connect_activate(move |entry| {
                let query = entry.text().trim().to_string();

                if query.is_empty() {
                    return;
                }

                let existing_tag = search_results
                    .borrow()
                    .iter()
                    .find(|tag| tag.name.eq_ignore_ascii_case(&query))
                    .cloned();

                if let Some(tag) = existing_tag {
                    add_tag(tag);
                    return;
                }

                match db.borrow().add_tag(&query) {
                    Ok(id) => {
                        add_tag(Tag {
                            id,
                            name: query,
                        });
                    }
                    Err(err) => {
                        eprintln!("Failed to create tag: {err}");
                    }
                }
            });
        }




        let _self = Self {
            root,
        };

        //register_person_avatar_edit_actions(&_self, fs, db);

        _self
    }
}
