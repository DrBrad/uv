use std::{fs, io};
use std::error::Error;
use std::future::poll_fn;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::task::Poll;
use gtk4::glib;
use crate::media::thumbnail::{image_thumbnail, video_thumbnail};
use crate::models::media::{MediaInput, MediaType};
use crate::storage::database::container_database::ContainerDatabase;
use crate::utils::sha256::SHA256;

use uv_format::{EncryptionAlgorithm, FileSystem};
use crate::CONTAINER_PATH;
use crate::models::file::{FileInput, FileType};
use crate::models::person::{Person, PersonInput};

pub async fn create_container(
    title: &str,
    password: Option<&str>,
    algorithm: EncryptionAlgorithm,
) -> Result<(FileSystem, ContainerDatabase), Box<dyn Error>> {
    fs::create_dir_all(CONTAINER_PATH).expect("Couldn't create container directory.");
    let container_path = format!("{}/{}.uv", CONTAINER_PATH, title.to_lowercase());

    let fs = match algorithm {
        EncryptionAlgorithm::None => FileSystem::create_unencrypted(&container_path, &title),
        (algorithm) => FileSystem::create(&container_path, &title, password, algorithm),
    }?;

    fs.create_dir_all("database").await.expect("Couldn't create database directory.");

    let db = ContainerDatabase::open(
        fs.clone(),
        "database/main.sqlite",
    ).await.expect("Failed to open database.");

    Ok((fs, db))
}

pub async fn open_container(
    container_path: &Path,
    password: Option<&str>,
) -> Result<(FileSystem, ContainerDatabase), Box<dyn Error>> {
    let fs = FileSystem::open(&container_path, password)?;

    fs.create_dir_all("database").await.expect("Couldn't create database directory.");

    let db = ContainerDatabase::open(
        fs.clone(),
        "database/main.sqlite",
    ).await.expect("Failed to open database.");

    Ok((fs, db))
}

pub async fn write_media(
    title: &str,
    mut paths: Vec<PathBuf>,
    fs: &FileSystem,
    db: &mut ContainerDatabase,
) -> Result<(i64), Box<dyn Error>> {
    let mut file_type_id = None;
    let mut file_id = Vec::new();

    while let Some(path) = paths.pop() {
        if path.is_file() {
            file_type_id = FileType::detect_file_type(&path)?;
            file_id.push(write_file(&path, fs, db).await?);

        } else if path.is_dir() {
            match fs::read_dir(&path) {
                Ok(entries) => {
                    for entry in entries {
                        match entry {
                            Ok(entry) => {
                                if !entry.file_type()?.is_symlink() {
                                    paths.push(entry.path());
                                }
                            }
                            Err(err) => {
                                eprintln!("Failed to read entry: {}", err);
                            }
                        }
                    }
                }
                Err(err) => {
                    eprintln!(
                        "Failed to read directory {}: {}",
                        path.display(),
                        err
                    );
                }
            }
        }
    }

    let media_type_id = if file_id.len() > 1 {
        Some(MediaType::Set)
    } else {
        match file_type_id {
            Some(FileType::Mp4 | FileType::Mov | FileType::Avi | FileType::Mkv) => Some(MediaType::Video),
            Some(FileType::Jpg | FileType::Png | FileType::Gif | FileType::Webp) => Some(MediaType::Image),
            None => unimplemented!(),
        }
    };

    let media_id = db.add_media(&MediaInput {
        title: title.to_string(),
        file_id,
        media_type_id
    })?;
    db.save().await?;

    Ok(media_id)
}

async fn write_file(
    path: &PathBuf,
    fs: &FileSystem,
    db: &mut ContainerDatabase,
) -> Result<(i64), Box<dyn Error>> {
    fs.create_dir_all("media").await?;
    fs.create_dir_all(".thumbnails").await?;

    let sha = SHA256::to_hex(&SHA256::hash_file(path)?);
    let media_path = format!("media/{}", sha);
    let thumbnail_path = format!(".thumbnails/{}", sha);

    let name = path.file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_string();

    let file_type_id = FileType::detect_file_type(path)?;

    let id = db.add_file(&FileInput {
        name,
        file: sha,
        file_type_id,
    })?;

    db.save().await?;

    if !fs.exists(&thumbnail_path).await? {
        let thumbnail_buf = match file_type_id {
            Some(FileType::Mp4 | FileType::Mov | FileType::Avi | FileType::Mkv) => video_thumbnail(path, 427, 240)?,
            Some(FileType::Jpg | FileType::Png | FileType::Gif | FileType::Webp) => image_thumbnail(path, 427, 240)?,
            None => unimplemented!(),
        };

        fs.write_file(&thumbnail_path, &thumbnail_buf).await?;
    }

    if !fs.exists(&media_path).await? {
        fs.import_file(path, &media_path).await?;
    }

    Ok(id)
}

pub async fn write_person_avatar(
    person: Person,
    buf: &Vec<u8>,
    fs: &FileSystem,
    db: &mut ContainerDatabase,
) -> Result<(), Box<dyn Error>> {
    fs.create_dir_all("avatars").await?;

    if let Some(avatar) = &person.avatar {
        fs.remove(format!("avatars/{}", avatar)).await?;
    }

    let sha = SHA256::to_hex(&SHA256::hash(buf));
    let avatar_path = format!("avatars/{}", sha);

    let person_id = person.id;
    let mut person_input = PersonInput::from(person);
    person_input.avatar = Some(sha);

    db.update_person(person_id, &person_input)?;

    db.save().await?;

    fs.write_file(
        &avatar_path,
        buf
    ).await?;

    Ok(())
}
