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


work on better handling for form submissions
work on passing details back after updates - currently nothing updates

cleanup whats sent back and forth between views & actions
change upload media to just home view, not entire container

add sets by making files a separate db
- then keep the media and allow files within media to be ids and an array of file ids
- keep thumbnail on media but not on files

add title and info to media view...

*/

fn main() {
    let app = App::new();
    app.run();
}
