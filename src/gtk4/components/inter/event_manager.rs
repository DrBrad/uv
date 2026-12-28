use std::cell::RefCell;
use std::rc::Rc;

#[derive(Debug, Clone)]
pub enum ContainerEvent {
    PersonUpdated(i64),
    PersonDeleted(i64),
    PersonCreated(i64),

    MediaUpdated(i64),
    MediaDeleted(i64),

    TagUpdated(i64),
    CategoryUpdated(i64),
}

type EventCallback = Rc<dyn Fn(&ContainerEvent)>;

#[derive(Clone, Default)]
pub struct EventManager {
    listeners: Rc<RefCell<Vec<EventCallback>>>,
}

impl EventManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn subscribe<F>(&self, callback: F)
    where
        F: Fn(&ContainerEvent) + 'static,
    {
        self.listeners
            .borrow_mut()
            .push(Rc::new(callback));
    }

    pub fn emit(&self, event: ContainerEvent) {
        let listeners = self.listeners.borrow().clone();

        for listener in listeners {
            listener(&event);
        }
    }
}
