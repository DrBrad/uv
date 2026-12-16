use gio::prelude::ListModelExt;
use gtk4::{Stack, StackPage, Widget};
use gtk4::prelude::{Cast, ObjectExt, WidgetExt};

use crate::gtk4::components::inter::stackable::Stackable;

const VIEW_KEY: &str = "uv-stackable-view";

pub trait Stacks {
    fn push_to_stack(&self, view: Box<dyn Stackable>);

    fn pop_stack(&self) -> bool;

    fn back_page(&self) -> bool;

    fn next_page(&self) -> bool;

    fn navigation_state(&self) -> (bool, bool);

    fn current_page_index(&self) -> Option<u32>;

    fn page_at(&self, index: u32) -> Option<Widget>;

    fn page_count(&self) -> u32;

    fn can_go_back(&self) -> bool;

    fn can_go_next(&self) -> bool;
}

impl Stacks for Stack {
    fn push_to_stack(&self, view: Box<dyn Stackable>) {
        let name = view.get_name();

        let existing = self.child_by_name(&name);

        let target = existing.clone()
            .or_else(|| self.visible_child());

        if let Some(target) = target {
            while let Some(index) = self.page_count().checked_sub(1) {
                let Some(child) = self.page_at(index) else {
                    break;
                };

                let matched = target.eq(&child);

                if matched && existing.is_none() {
                    break;
                }

                self.remove(&child);

                if matched {
                    break;
                }
            }
        }

        let root = view.get_root().clone();

        unsafe {
            root.set_data(VIEW_KEY, view);
        }

        self.add_named(&root, Some(&name));
        self.set_visible_child_name(&name);
    }

    fn pop_stack(&self) -> bool {
        let count = self.page_count();

        if count <= 1 {
            return false;
        }

        let Some(child) = self.page_at(count - 1) else {
            return false;
        };

        if self.visible_child().as_ref() == Some(&child) {
            let Some(previous) = self.page_at(count - 2) else {
                return false;
            };

            self.set_visible_child(&previous);
        }

        self.remove(&child);

        true
    }

    fn back_page(&self) -> bool {
        let Some(index) = self.current_page_index() else {
            return false;
        };

        if index == 0 {
            return false;
        }

        let Some(previous) = self.page_at(index - 1) else {
            return false;
        };

        self.set_visible_child(&previous);

        self.visible_child().as_ref() == Some(&previous)
    }

    fn next_page(&self) -> bool {
        let Some(index) = self.current_page_index() else {
            return false;
        };

        if index + 1 >= self.page_count() {
            return false;
        }

        let Some(next) = self.page_at(index + 1) else {
            return false;
        };

        self.set_visible_child(&next);

        self.visible_child().as_ref() == Some(&next)
    }

    fn navigation_state(&self) -> (bool, bool) {
        let Some(index) = self.current_page_index() else {
            return (false, false);
        };

        (
            index > 0,
            index + 1 < self.page_count(),
        )
    }

    fn current_page_index(&self) -> Option<u32> {
        let current = self.visible_child()?;

        (0..self.page_count()).find(|&index| {
            self.page_at(index)
                .is_some_and(|child| current.eq(&child))
        })
    }

    fn page_at(&self, index: u32) -> Option<Widget> {
        self.pages()
            .item(index)?
            .downcast::<StackPage>()
            .ok()
            .map(|page| page.child())
    }

    fn page_count(&self) -> u32 {
        self.pages().n_items()
    }

    fn can_go_back(&self) -> bool {
        self.navigation_state().0
    }

    fn can_go_next(&self) -> bool {
        self.navigation_state().1
    }
}
