mod utils;
mod gtk4;
mod db;

use crate::db::person::{HairColor, Person, PersonInput, Race};
use crate::gtk4::app::App;
use crate::utils::container_database::ContainerDatabase;
use crate::utils::filesystem::FileSystem;

const CONTAINER_PATH: &str = "./containers";

fn main() {
    let app = App::new();
    //app.run();

    let fs = FileSystem::open("./containers/test.uv", "password").unwrap();
    println!("{:?}", fs.file_exists("database/main.sqlite"));

    let mut db = ContainerDatabase::open(
        fs.clone(),
        "database/main.sqlite",
    ).unwrap();
    //db.save().unwrap();
    println!("{:?}", db.get_random_people(5));

    /*
    let person = PersonInput {
        first_name: String::from("Jill"),
        last_name: None,
        age: Some(54),
        thumbnail: None,
        notes: None,
        race_id: Some(Race::White),
        hair_color_id: Some(HairColor::Brunette),
    };

    match db.add_person(&person) {
        Ok(s) => {
            print!("Added with status: {:?}", s);
        }
        Err(e) => {
            println!("Failed to add person: {}", e);
        }
    };

    db.save().unwrap();
    */
}
