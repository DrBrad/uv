use gtk4::Widget;

pub trait Stackable {

    fn get_name(&self) -> String;

    fn get_root(&self) -> &Widget;

    fn upcast(self) -> Box<dyn Stackable>;
}