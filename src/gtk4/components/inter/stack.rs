use gio::prelude::ListModelExt;
use gtk4::{Stack, StackPage, Widget};
use gtk4::prelude::{Cast, ObjectExt, WidgetExt};
use crate::gtk4::components::inter::stackable::Stackable;
use crate::gtk4::components::title_bar::TitleBar;

const VIEW_KEY: &str = "uv-stackable-view";

pub trait Stacks {

    fn push_to_stack(&self, view: Box<dyn Stackable>);

    fn pop_stack(&self);

    fn back_page(&self) -> Option<(bool, bool)>;

    fn next_page(&self) -> Option<(bool, bool)>;
}

impl Stacks for Stack {

    fn push_to_stack(&self, view: Box<dyn Stackable>) {
        let name = view.get_name();

        let existing = self.child_by_name(&name);
        let target = existing.clone()
            .or_else(|| self.visible_child());

        if let Some(target) = target {
            let pages = self.pages();

            while pages.n_items() > 0 {
                let page = pages.item(pages.n_items() - 1)
                    .expect("Failed to get page")
                    .downcast::<StackPage>()
                    .expect("Item is not a StackPage");

                let child = page.child();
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

    fn pop_stack(&self) {
        let pages = self.pages();
        let count = pages.n_items();

        if count <= 1 {
            return;
        }

        let page = pages.item(count - 1)
            .expect("Failed to get page")
            .downcast::<StackPage>()
            .expect("Item is not a StackPage");

        let child = page.child();

        if self.visible_child().as_ref() == Some(&child) {
            let previous = pages.item(count - 2)
                .expect("Failed to get previous page")
                .downcast::<StackPage>()
                .expect("Item is not a StackPage");

            self.set_visible_child(&previous.child());
        }

        self.remove(&child);
    }

    fn back_page(&self) -> Option<(bool, bool)> {
        if let Some(current) = self.visible_child() {
            let pages = self.pages();
            let count = pages.n_items();

            let index = (0..count).find(|&i| {
                pages.item(i)
                    .and_then(|item| item.downcast::<StackPage>().ok())
                    .is_some_and(|page| current.eq(&page.child()))
            });

            if let Some(i) = index {
                if i > 0 {
                    let previous = pages.item(i - 1)
                        .expect("Failed to get previous page")
                        .downcast::<StackPage>()
                        .expect("Item is not a StackPage");

                    self.set_visible_child(&previous.child());

                    //title_bar.back.set_sensitive(i > 1);
                    //title_bar.next.set_sensitive(true);
                    return Some((i > 1, true));
                }
            }
        }

        None
    }

    fn next_page(&self) -> Option<(bool, bool)> {
        if let Some(current) = self.visible_child() {
            let pages = self.pages();
            let count = pages.n_items();

            let index = (0..count).find(|&i| {
                pages.item(i)
                    .and_then(|item| item.downcast::<StackPage>().ok())
                    .is_some_and(|page| current.eq(&page.child()))
            });

            if let Some(i) = index {
                if i + 1 < count {
                    let next = pages.item(i + 1)
                        .expect("Failed to get next page")
                        .downcast::<StackPage>()
                        .expect("Item is not a StackPage");

                    self.set_visible_child(&next.child());

                    //title_bar.back.set_sensitive(true);
                    //title_bar.next.set_sensitive(i + 2 < count);
                    return Some((true, i +2 < count));
                }
            }
        }

        None
    }
}
/*
fn remove_view(stack: &Stack, child: &Widget) {
    stack.remove(child);

    let view = unsafe {
        child.steal_data::<Box<dyn Stackable>>(VIEW_KEY)
    };
}
*/

