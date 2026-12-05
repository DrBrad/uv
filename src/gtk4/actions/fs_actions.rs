use crate::gtk4::components::inter::stack::Stacks;
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::lock_view::LockView;
use crate::gtk4::components::main_view::MainView;
use crate::gtk4::windows::main_window::MainWindow;
use crate::storage::filesystem::FileSystem;
use gio::prelude::ActionMapExt;
use gio::{SimpleAction, SimpleActionGroup};
use gtk4::prelude::{EditableExt, EntryExt, ObjectExt, WidgetExt};

pub fn register_fs_actions(window: &MainWindow) {
    let actions = SimpleActionGroup::new();

    //lock_view.root.insert_action_group("fs", Some(&actions));

    let action = SimpleAction::new("import", None);
    action.connect_activate({
        move |_, _| {
        }
    });
    actions.add_action(&action);

    let action = SimpleAction::new("export", None);
    action.connect_activate({
        move |action, _| {
        }
    });
    actions.add_action(&action);
}
