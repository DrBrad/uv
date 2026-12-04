mod utils;
mod gtk4;
mod db;

use crate::db::person::{HairColor, Person, PersonInput, Race};
use crate::gtk4::app::App;
use crate::utils::container_database::ContainerDatabase;
use crate::utils::filesystem::FileSystem;
use crate::utils::sha256::SHA256;

const CONTAINER_PATH: &str = "./containers";

fn main() {
    let app = App::new();
    app.run();

    /*
    let fs = FileSystem::open("./containers/test.uv", "password").unwrap();

    if !fs.directory_exists("database").unwrap() {
        fs.create_directory("database").unwrap();
    }
    println!("{:?}", fs.file_exists("database/main.sqlite"));

    let mut db = ContainerDatabase::open(
        fs.clone(),
        "database/main.sqlite",
    ).unwrap();
    //db.save().unwrap();
    println!("{:?}", db.get_random_people(5));
    */

    /*
    if !fs.directory_exists("media").unwrap() {
        fs.create_directory("media").unwrap();
    }
    fs.write_file_from_disk("/Users/brad/Downloads/PXL_20261129_170141523.jpg", "media/test.jpg").unwrap();

    let person = db.get_person(1).unwrap().unwrap();
    let mut person_input = PersonInput::from(person);
    person_input.thumbnail = Some(String::from("test.jpg"));

    db.update_person(1, &person_input).unwrap();

    db.save().unwrap();

    fs.extract_file("media/test.jpg", "/Users/brad/Downloads/test.jpg").unwrap();
    */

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
