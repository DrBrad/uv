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
use crate::gtk4::components::inter::stack::Stacks;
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

pub fn register_fs_stack_actions(window: &MainWindow, fs_view: &FileSystemView) {
    let actions = SimpleActionGroup::new();

    fs_view.root.insert_action_group("fs", Some(&actions));

    let action = SimpleAction::new("view", Some(&VariantTy::new("a{sv}").unwrap()));
    //let action = SimpleAction::new("open", Some(&glib::VariantTy::BYTE_STRING));//Some(&glib::VariantTy::ANY));
    action.connect_activate({
        //let window = window.clone();
        let fs_view = fs_view.clone();
        move |_, param| {
            if let Some(param) = param {
                if let Some(dict) = param.get::<VariantDict>() {
                    if let Some(name) = dict.lookup::<String>("name").ok().unwrap() {
                        let view = match name.as_str() {
                            "media_view" => {
                                let media = dict.lookup::<Media>("media").ok().unwrap().unwrap();
                                MediaView::from_media(&media, &*fs_view.fs.borrow(), &mut *fs_view.db.borrow_mut()).upcast()
                            }
                            "person_view" => {
                                let person = dict.lookup::<Person>("person").ok().unwrap().unwrap();
                                PersonView::from_person(&person, &*fs_view.fs.borrow()).upcast()
                            }
                            _ => unimplemented!()
                        };

                        fs_view.stack.push_to_stack(view);
                    }
                }
            }
        }
    });
    actions.add_action(&action);


    let action = SimpleAction::new("back", None);
    action.connect_activate({
        let stack = fs_view.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            stack.back_page();
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("next", None);
    action.connect_activate({
        let stack = fs_view.stack.clone();
        let title_bar = window.title_bar.clone();
        move |_, _| {
            stack.next_page();
        }
    });
    actions.add_action(&action);
}
