mod utils;
mod gtk4;
use crate::gtk4::app::App;

const CONTAINER_PATH: &str = "./containers";

fn main() {
    let app = App::new();
    app.run();
}
