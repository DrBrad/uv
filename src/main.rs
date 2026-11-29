mod utils;
mod gtk4;
use crate::gtk4::app::App;
use crate::utils::container::{read_container_title, Container};

const CONTAINER_PATH: &str = "./containers";

fn main() -> Result<(), rusqlite::Error> {
    //init("password")

    let app = App::new();
    //app.run();


    println!("{}", read_container_title(
        "/Users/brad/Downloads/z/bla.uv"
    ).unwrap());

    Ok(())
}
