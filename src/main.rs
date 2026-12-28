extern crate core;

mod utils;
mod gtk4;
mod models;
mod storage;
mod media;

use crate::gtk4::app::App;

const CONTAINER_PATH: &str = "./containers";

/*
Restyle
form.css
media_tags_edit_pop.css

make sure we style slider for the avatar editor


work on better handling for form submissions
work on passing details back after updates - currently nothing updates

*/

fn main() {
    let app = App::new();
    app.run();
}
