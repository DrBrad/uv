mod utils;
mod gtk4;
mod db;

use crate::gtk4::app::App;

const CONTAINER_PATH: &str = "./containers";

fn main() {
    let app = App::new();
    app.run();

    //let fs = FileSystem::open("./containers/test.uv", "password").unwrap();
    //println!("{:?}", fs.file_exists("database/main.sqlite"));

    /*
    let mut db = ContainerDatabase::open(
        fs.clone(),
        "database/main.sqlite",
    ).unwrap();
    db.save().unwrap();
    */
}
