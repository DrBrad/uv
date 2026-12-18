use std::fs;
use crate::media::thumbnail::{image_thumbnail, video_thumbnail};
use crate::models::media::{MediaInput, MediaType};
use crate::storage::database::container_database::ContainerDatabase;
use crate::storage::filesystem::FileSystem;
use crate::utils::sha256::SHA256;
use std::path::Path;

pub fn write_media(path: &Path, fs: &FileSystem, db: &mut ContainerDatabase) {
    if path.is_file() {
        println!("File dropped: {}", path.display().to_string());
        write_media_file(path, fs, db);

    } else if path.is_dir() {
        println!("Directory dropped: {}", path.display());

        match fs::read_dir(path) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => {
                            write_media(&entry.path(), fs, db);
                        }
                        Err(err) => {
                            eprintln!("Failed to read entry: {}", err);
                        }
                    }
                }
            }
            Err(err) => {
                eprintln!("Failed to read directory {}: {}", path.display(), err);
            }
        }
    }
}

fn write_media_file(path: &Path, fs: &FileSystem, db: &mut ContainerDatabase) {
    match SHA256::hash_file(&path) {
        Ok(sha) => {
            let sha = SHA256::to_hex(&sha);

            let title = path.file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default();

            let extension = path.extension()
                .and_then(|s| s.to_str())
                .unwrap_or_default();

            let media_type_id = MediaType::from_extension(extension);
            match media_type_id {
                Some(media_type) => {
                    let thumbnail_buf = match media_type.is_video() {
                        true => video_thumbnail(&path, 427, 240).expect("Failed to thumbnail"),
                        false => image_thumbnail(&path, 427, 240).expect("Failed to thumbnail.")
                    };

                    match db.add_media(&MediaInput {
                        title: title.to_string(),
                        file: sha.clone(),
                        media_type_id,
                    }) {
                        Ok(_) => {
                            db.save().expect("Unable to save database.");

                            if !fs.directory_exists("media").expect("Failed to find media.") {
                                fs.create_directory("media").expect("Failed to create directory.");
                            }

                            fs.write_file_from_disk(&path.display().to_string(), &format!("media/{}", sha)).expect("Unable to write file to container.");

                            if !fs.directory_exists(".thumbnails").expect("Failed to find thumbnail.") {
                                fs.create_directory(".thumbnails").expect("Failed to create directory.");
                            }

                            fs.write_file(&format!(".thumbnails/{}", sha), &thumbnail_buf).expect("Unable to write file to container.");

                            println!("Wrote media to container.");
                        }
                        Err(e) => {
                            eprintln!("File already exists in database: {}", e);
                        }
                    }
                }
                None => {}
            }
        }
        Err(e) => {
            eprintln!("{}", e);
        }
    }
}
