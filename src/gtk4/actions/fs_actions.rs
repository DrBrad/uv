use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::fs_view::FileSystemView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::filesystem::FileSystem;
use gio::prelude::{ActionMapExt, Cast, ListModelExt};
use gio::{SimpleAction, SimpleActionGroup};
use gio::glib::{VariantDict, VariantTy};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};
use gtk4::StackPage;
use crate::gtk4::components::media_view::MediaView;
use crate::gtk4::components::person_view::PersonView;
use crate::models::media::Media;
use crate::models::person::Person;

pub fn register_fs_actions(window: &MainWindow) {
    let actions = SimpleActionGroup::new();

    //main_view.root.insert_action_group("fs", Some(&actions));



    let action = SimpleAction::new("import", None);
    action.connect_activate({
        move |_, _| {
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("export", None);
    action.connect_activate({
        move |_, _| {
        }
    });
    actions.add_action(&action);
}

pub fn register_fs_stack_actions(main_view: &FileSystemView) {
    let actions = SimpleActionGroup::new();

    main_view.root.insert_action_group("fs", Some(&actions));

    let action = SimpleAction::new("view", Some(&VariantTy::new("a{sv}").unwrap()));
    //let action = SimpleAction::new("open", Some(&glib::VariantTy::BYTE_STRING));//Some(&glib::VariantTy::ANY));
    action.connect_activate({
        //let window = window.clone();
        let main_view = main_view.clone();
        move |_, param| {
            if let Some(param) = param {
                if let Some(dict) = param.get::<VariantDict>() {
                    if let Some(name) = dict.lookup::<String>("name").ok().unwrap() {
                        let view = match name.as_str() {
                            "media_view" => {
                                let media = dict.lookup::<Media>("media").ok().unwrap().unwrap();
                                MediaView::from_media(&media, &*main_view.fs.borrow()).upcast()
                            }
                            "person_view" => {
                                let person = dict.lookup::<Person>("person").ok().unwrap().unwrap();
                                PersonView::from_person(&person, &*main_view.fs.borrow()).upcast()
                            }
                            _ => unimplemented!()
                        };

                        main_view.stack.push_to_stack(view);
                    }
                }
            }
        }
    });
    actions.add_action(&action);


}
