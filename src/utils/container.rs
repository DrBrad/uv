use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Component, Path};

use aes_gcm::{
    Aes256Gcm,
    Nonce,
    aead::{Aead, KeyInit},
};

use argon2::{
    Algorithm,
    Argon2,
    Params,
    Version,
};

use zeroize::Zeroizing;
use crate::utils::container;
// ==================================================
// CONSTANTS
// ==================================================

const MAGIC: &[u8; 8] = b"BLACON01";
const VERSION: u32 = 1;

const MAX_FILES: usize = 1000;
const MAX_FREE_BLOCKS: usize = 10000;
const NAME_SIZE: usize = 256;

const SALT_SIZE: usize = 16;
const NONCE_SIZE: usize = 12;
const TAG_SIZE: usize = 16;
const VERIFY_SIZE: usize = NONCE_SIZE + TAG_SIZE;

const TITLE_SIZE: usize = 256;
const HEADER_SIZE: u64 = 328;
const ENTRY_SIZE: u64 = 283;
const FREE_ENTRY_SIZE: u64 = 16;

const FREE_START: u64 =
    HEADER_SIZE + MAX_FILES as u64 * ENTRY_SIZE;

const DATA_START: u64 =
    FREE_START + MAX_FREE_BLOCKS as u64 * FREE_ENTRY_SIZE;

// ==================================================
// STRUCTURES
// ==================================================

#[derive(Debug, Clone)]
struct FileEntry {
    id: u64,
    name: String,
    offset: u64,
    size: u64,
    slot: usize,
}

#[derive(Debug, Clone)]
struct FreeBlock {
    offset: u64,
    size: u64,
}

pub struct Container {
    file: File,
    files: Vec<FileEntry>,
    free_blocks: Vec<FreeBlock>,
    next_id: u64,

    title: String,

    salt: [u8; SALT_SIZE],
    verifier: [u8; VERIFY_SIZE],

    key: Zeroizing<[u8; 32]>,
}

// ==================================================
// ERROR HELPERS
// ==================================================

fn invalid_data(message: &str) -> io::Error {
    io::Error::new(
        io::ErrorKind::InvalidData,
        message,
    )
}

// ==================================================
// PATH VALIDATION
// ==================================================

fn validate_container_path(name: &str) -> io::Result<()> {

    if name.is_empty() || name.len() > NAME_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid container path",
        ));
    }

    if name.starts_with('/') || name.contains('\\') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Invalid container path",
        ));
    }

    let path = Path::new(name);

    for component in path.components() {
        match component {
            Component::Normal(_) => {}
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Invalid container path",
                ));
            }
        }
    }

    Ok(())
}

// ==================================================
// CRYPTOGRAPHY
// ==================================================

fn derive_key(
    password: &str,
    salt: &[u8; SALT_SIZE],
) -> io::Result<Zeroizing<[u8; 32]>> {

    let params = Params::new(
        64 * 1024,
        3,
        1,
        Some(32),
    ).map_err(|e| io::Error::new(
        io::ErrorKind::InvalidInput,
        e.to_string(),
    ))?;

    let argon2 = Argon2::new(
        Algorithm::Argon2id,
        Version::V0x13,
        params,
    );

    let mut key = Zeroizing::new([0u8; 32]);

    argon2.hash_password_into(
        password.as_bytes(),
        salt,
        &mut *key,
    ).map_err(|e| io::Error::new(
        io::ErrorKind::Other,
        e.to_string(),
    ))?;

    Ok(key)
}

// --------------------------------------------------
// ENCRYPT
// --------------------------------------------------

fn encrypt_data(
    key: &[u8; 32],
    plaintext: &[u8],
) -> io::Result<Vec<u8>> {

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| invalid_data("Invalid encryption key"))?;

    let mut nonce_bytes = [0u8; NONCE_SIZE];

    rand::fill(&mut nonce_bytes);
    //OsRng.fill_bytes(&mut nonce_bytes);

    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher.encrypt(
        nonce,
        plaintext,
    ).map_err(|_| io::Error::new(
        io::ErrorKind::Other,
        "Encryption failed",
    ))?;

    let mut output = Vec::with_capacity(
        NONCE_SIZE + ciphertext.len(),
    );

    output.extend_from_slice(&nonce_bytes);
    output.extend_from_slice(&ciphertext);

    Ok(output)
}

// --------------------------------------------------
// DECRYPT
// --------------------------------------------------

fn decrypt_data(
    key: &[u8; 32],
    encrypted: &[u8],
) -> io::Result<Vec<u8>> {

    if encrypted.len() < NONCE_SIZE + TAG_SIZE {
        return Err(invalid_data(
            "Encrypted data is too short",
        ));
    }

    let cipher = Aes256Gcm::new_from_slice(key)
        .map_err(|_| invalid_data("Invalid encryption key"))?;

    let nonce = Nonce::from_slice(
        &encrypted[..NONCE_SIZE],
    );

    let ciphertext = &encrypted[NONCE_SIZE..];

    cipher.decrypt(
        nonce,
        ciphertext,
    ).map_err(|_| io::Error::new(
        io::ErrorKind::PermissionDenied,
        "Decryption failed: incorrect password or corrupted data",
    ))
}

// ==================================================
// HEADER
// ==================================================

fn write_header(
    file: &mut File,
    title: &str,
    file_count: usize,
    free_count: usize,
    next_id: u64,
    salt: &[u8; SALT_SIZE],
    verifier: &[u8; VERIFY_SIZE],
) -> io::Result<()> {

    if file_count > MAX_FILES
        || free_count > MAX_FREE_BLOCKS
    {
        return Err(invalid_data(
            "Invalid container metadata count",
        ));
    }

    if title.len() > TITLE_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Archive title too long",
        ));
    }

    file.seek(SeekFrom::Start(0))?;

    // Existing header.
    file.write_all(MAGIC)?;
    file.write_all(&VERSION.to_le_bytes())?;

    // Unencrypted archive title.
    let mut title_buffer = [0u8; TITLE_SIZE];

    title_buffer[..title.len()]
        .copy_from_slice(title.as_bytes());

    file.write_all(&title_buffer)?;

    file.write_all(
        &(file_count as u32).to_le_bytes(),
    )?;

    file.write_all(
        &(free_count as u32).to_le_bytes(),
    )?;

    file.write_all(&next_id.to_le_bytes())?;

    file.write_all(salt)?;
    file.write_all(verifier)?;

    Ok(())
}

// ==================================================
// INDEX
// ==================================================

fn write_entry(
    file: &mut File,
    entry: &FileEntry,
) -> io::Result<()> {

    if entry.name.len() > NAME_SIZE {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "Filename too long",
        ));
    }

    let position =
        HEADER_SIZE + entry.slot as u64 * ENTRY_SIZE;

    file.seek(SeekFrom::Start(position))?;

    file.write_all(&[1])?;
    file.write_all(&entry.id.to_le_bytes())?;
    file.write_all(&entry.offset.to_le_bytes())?;
    file.write_all(&entry.size.to_le_bytes())?;

    file.write_all(
        &(entry.name.len() as u16).to_le_bytes(),
    )?;

    let mut name_buffer = [0u8; NAME_SIZE];

    name_buffer[..entry.name.len()]
        .copy_from_slice(entry.name.as_bytes());

    file.write_all(&name_buffer)?;

    Ok(())
}

fn clear_entry(
    file: &mut File,
    slot: usize,
) -> io::Result<()> {

    let position =
        HEADER_SIZE + slot as u64 * ENTRY_SIZE;

    file.seek(SeekFrom::Start(position))?;
    file.write_all(&[0])?;

    Ok(())
}

fn read_entries(
    file: &mut File,
) -> io::Result<Vec<FileEntry>> {

    let mut entries = Vec::new();

    let file_length = file.metadata()?.len();

    for slot in 0..MAX_FILES {

        let position =
            HEADER_SIZE + slot as u64 * ENTRY_SIZE;

        file.seek(SeekFrom::Start(position))?;

        let mut buffer = [0u8; ENTRY_SIZE as usize];

        file.read_exact(&mut buffer)?;

        if buffer[0] == 0 {
            continue;
        }

        if buffer[0] != 1 {
            return Err(invalid_data(
                "Invalid index entry",
            ));
        }

        let id = u64::from_le_bytes(
            buffer[1..9].try_into().unwrap(),
        );

        let offset = u64::from_le_bytes(
            buffer[9..17].try_into().unwrap(),
        );

        let size = u64::from_le_bytes(
            buffer[17..25].try_into().unwrap(),
        );

        let name_len = u16::from_le_bytes(
            buffer[25..27].try_into().unwrap(),
        ) as usize;

        if name_len == 0 || name_len > NAME_SIZE {
            return Err(invalid_data(
                "Invalid filename length",
            ));
        }

        let name = String::from_utf8(
            buffer[27..27 + name_len].to_vec(),
        ).map_err(|_| invalid_data(
            "Invalid filename encoding",
        ))?;

        validate_container_path(&name)
            .map_err(|_| invalid_data(
                "Invalid stored container path",
            ))?;

        let end = offset.checked_add(size)
            .ok_or_else(|| invalid_data(
                "Invalid file offset",
            ))?;

        if offset < DATA_START || end > file_length {
            return Err(invalid_data(
                "File entry points outside container",
            ));
        }

        entries.push(FileEntry {
            id,
            name,
            offset,
            size,
            slot,
        });
    }

    Ok(entries)
}

// ==================================================
// FREE SPACE
// ==================================================

fn save_free_blocks(
    file: &mut File,
    blocks: &[FreeBlock],
) -> io::Result<()> {

    if blocks.len() > MAX_FREE_BLOCKS {
        return Err(invalid_data(
            "Too many free blocks",
        ));
    }

    for (index, block) in blocks.iter().enumerate() {

        let position =
            FREE_START + index as u64 * FREE_ENTRY_SIZE;

        file.seek(SeekFrom::Start(position))?;

        file.write_all(&block.offset.to_le_bytes())?;
        file.write_all(&block.size.to_le_bytes())?;
    }

    Ok(())
}

fn load_free_blocks(
    file: &mut File,
    count: usize,
) -> io::Result<Vec<FreeBlock>> {

    if count > MAX_FREE_BLOCKS {
        return Err(invalid_data(
            "Invalid free block count",
        ));
    }

    let file_length = file.metadata()?.len();

    let mut blocks = Vec::new();

    for index in 0..count {

        let position =
            FREE_START + index as u64 * FREE_ENTRY_SIZE;

        file.seek(SeekFrom::Start(position))?;

        let mut offset = [0u8; 8];
        let mut size = [0u8; 8];

        file.read_exact(&mut offset)?;
        file.read_exact(&mut size)?;

        let offset = u64::from_le_bytes(offset);
        let size = u64::from_le_bytes(size);

        let end = offset.checked_add(size)
            .ok_or_else(|| invalid_data(
                "Invalid free block",
            ))?;

        if size == 0
            || offset < DATA_START
            || end > file_length
        {
            return Err(invalid_data(
                "Invalid free block bounds",
            ));
        }

        blocks.push(FreeBlock {
            offset,
            size,
        });
    }

    blocks.sort_by_key(|block| block.offset);

    for pair in blocks.windows(2) {
        if pair[0].offset + pair[0].size > pair[1].offset {
            return Err(invalid_data(
                "Overlapping free blocks",
            ));
        }
    }

    Ok(blocks)
}

fn find_best_free_block(
    blocks: &[FreeBlock],
    required: u64,
) -> Option<usize> {

    blocks
        .iter()
        .enumerate()
        .filter(|(_, block)| block.size >= required)
        .min_by_key(|(_, block)| block.size)
        .map(|(index, _)| index)
}

fn allocate_block(
    blocks: &mut Vec<FreeBlock>,
    required: u64,
) -> Option<u64> {

    let index = find_best_free_block(
        blocks,
        required,
    )?;

    let block = &mut blocks[index];

    let offset = block.offset;

    block.offset += required;
    block.size -= required;

    if block.size == 0 {
        blocks.remove(index);
    }

    Some(offset)
}

fn release_block(
    blocks: &mut Vec<FreeBlock>,
    offset: u64,
    size: u64,
) {

    if size == 0 {
        return;
    }

    blocks.push(FreeBlock {
        offset,
        size,
    });

    blocks.sort_by_key(|block| block.offset);

    let mut merged: Vec<FreeBlock> = Vec::new();

    for block in blocks.drain(..) {

        if let Some(last) = merged.last_mut() {

            if last.offset + last.size == block.offset {
                last.size += block.size;
                continue;
            }
        }

        merged.push(block);
    }

    *blocks = merged;
}

// ==================================================
// CONTAINER
// ==================================================

impl Container {

    // --------------------------------------------------
    // CREATE
    // --------------------------------------------------

    pub fn create(
        path: &str,
        title: &str,
        password: &str,
    ) -> io::Result<Self> {
        let mut salt = [0u8; SALT_SIZE];

        rand::fill(&mut salt);
        //OsRng.fill_bytes(&mut salt);

        let key = derive_key(password, &salt)?;

        // Encrypt empty plaintext to create
        // an authenticated password verifier.

        let verifier_vec = encrypt_data(
            &key,
            &[],
        )?;

        let verifier: [u8; VERIFY_SIZE] =
            verifier_vec.try_into().map_err(|_| {
                invalid_data("Invalid password verifier")
            })?;

        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)?;

        file.set_len(DATA_START)?;

        write_header(
            &mut file,
            title,
            0,
            0,
            1,
            &salt,
            &verifier,
        )?;

        file.sync_all()?;

        Ok(Self {
            file,
            title: title.to_string(),
            files: Vec::new(),
            free_blocks: Vec::new(),
            next_id: 1,
            salt,
            verifier,
            key,
        })
    }

    pub fn create_from_files(
        container_path: &str,
        title: &str,
        source_files: &[&str],
        password: &str,
    ) -> io::Result<Self> {
        let mut container = Container::create(
            container_path,
            title,
            password,
        )?;

        for source in source_files {
            let source_path = Path::new(source);
            let name = source_path
                .file_name()
                .and_then(|n| n.to_str())
                .ok_or_else(|| io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "Invalid filename",
                ))?
                .to_string();

            container.insert(
                source,
                &name,
            )?;
        }

        println!(
            "Created encrypted container with {} files",
            container.files.len(),
        );

        Ok(container)
    }

    // --------------------------------------------------
    // OPEN
    // --------------------------------------------------

    pub fn open(
        path: &str,
        password: &str,
    ) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(path)?;

        if file.metadata()?.len() < HEADER_SIZE {
            return Err(invalid_data(
                "Incomplete container header",
            ));
        }

        let mut magic = [0u8; 8];
        file.read_exact(&mut magic)?;

        if &magic != MAGIC {
            return Err(invalid_data(
                "Invalid container",
            ));
        }

        let mut version = [0u8; 4];
        file.read_exact(&mut version)?;

        let mut title = [0u8; TITLE_SIZE];
        let mut file_count = [0u8; 4];
        let mut free_count = [0u8; 4];
        let mut next_id = [0u8; 8];

        let mut salt = [0u8; SALT_SIZE];
        let mut verifier = [0u8; VERIFY_SIZE];


        file.read_exact(&mut title)?;

        let end = title.iter()
            .position(|&byte| byte == 0)
            .unwrap_or(TITLE_SIZE);

        let title = std::str::from_utf8(
            &title[..end]
        ).map_err(|_| invalid_data(
            "Invalid archive title encoding",
        ))?;

        file.read_exact(&mut file_count)?;
        file.read_exact(&mut free_count)?;
        file.read_exact(&mut next_id)?;
        file.read_exact(&mut salt)?;
        file.read_exact(&mut verifier)?;

        if u32::from_le_bytes(version) != VERSION {
            return Err(invalid_data(
                "Unsupported container version",
            ));
        }

        let file_count =
            u32::from_le_bytes(file_count) as usize;

        let free_count =
            u32::from_le_bytes(free_count) as usize;

        if file_count > MAX_FILES {
            return Err(invalid_data(
                "Invalid file count",
            ));
        }

        if free_count > MAX_FREE_BLOCKS {
            return Err(invalid_data(
                "Invalid free block count",
            ));
        }

        if file.metadata()?.len() < DATA_START {
            return Err(invalid_data(
                "Incomplete container",
            ));
        }

        let key = derive_key(password, &salt)?;

        // Verify password before accepting container.

        let verified = decrypt_data(
            &key,
            &verifier,
        )?;

        if !verified.is_empty() {
            return Err(invalid_data(
                "Invalid password verifier",
            ));
        }

        let files = read_entries(&mut file)?;

        if files.len() != file_count {
            return Err(invalid_data(
                "File count mismatch",
            ));
        }

        let free_blocks = load_free_blocks(
            &mut file,
            free_count,
        )?;

        Ok(Self {
            file,
            title: title.to_string(),
            files,
            free_blocks,
            next_id: u64::from_le_bytes(next_id),
            salt,
            verifier,
            key,
        })
    }

    // --------------------------------------------------
    // SAVE
    // --------------------------------------------------

    pub fn save(&mut self) -> io::Result<()> {
        save_free_blocks(
            &mut self.file,
            &self.free_blocks,
        )?;

        write_header(
            &mut self.file,
            &self.title,
            self.files.len(),
            self.free_blocks.len(),
            self.next_id,
            &self.salt,
            &self.verifier,
        )?;

        self.file.sync_all()
    }

    // --------------------------------------------------
    // FILE LOOKUP
    // --------------------------------------------------

    pub fn file_exists(&self, name: &str) -> bool {
        self.files.iter().any(
            |entry| entry.name == name
        )
    }

    // --------------------------------------------------
    // INSERT FILE
    // --------------------------------------------------

    pub fn insert(
        &mut self,
        source_path: &str,
        container_path: &str,
    ) -> io::Result<()> {

        let name = container_path.replace('\\', "/");

        validate_container_path(&name)?;

        if self.file_exists(&name) {
            return Err(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "File already exists",
            ));
        }

        if self.files.len() >= MAX_FILES {
            return Err(io::Error::new(
                io::ErrorKind::Other,
                "Container is full",
            ));
        }

        let slot = (0..MAX_FILES)
            .find(|slot| {
                !self.files.iter().any(
                    |entry| entry.slot == *slot
                )
            })
            .ok_or_else(|| invalid_data(
                "No free index slots",
            ))?;

        // Read original file.

        let plaintext = fs::read(source_path)?;

        // Encrypt original file.

        let encrypted = encrypt_data(
            &self.key,
            &plaintext,
        )?;

        let size = encrypted.len() as u64;

        // Allocate storage.

        let offset = if let Some(offset) =
            allocate_block(
                &mut self.free_blocks,
                size,
            )
        {
            offset
        } else {

            let offset = self.file.metadata()?.len();

            let end = offset.checked_add(size)
                .ok_or_else(|| invalid_data(
                    "File too large",
                ))?;

            self.file.set_len(end)?;

            offset
        };

        // Write encrypted bytes.

        self.file.seek(SeekFrom::Start(offset))?;

        self.file.write_all(&encrypted)?;

        let entry = FileEntry {
            id: self.next_id,
            name,
            offset,
            size,
            slot,
        };

        write_entry(
            &mut self.file,
            &entry,
        )?;

        self.next_id = self.next_id.checked_add(1)
            .ok_or_else(|| invalid_data(
                "File ID overflow",
            ))?;

        self.files.push(entry);

        self.save()
    }

    // --------------------------------------------------
    // EXTRACT ONE FILE
    // --------------------------------------------------

    pub fn extract_file(
        &mut self,
        name: &str,
        output_directory: &str,
    ) -> io::Result<()> {

        let entry = self.files.iter()
            .find(|entry| entry.name == name)
            .cloned()
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::NotFound,
                "File not found",
            ))?;

        validate_container_path(&entry.name)
            .map_err(|_| invalid_data(
                "Invalid stored file path",
            ))?;

        let encrypted_size =
            usize::try_from(entry.size)
                .map_err(|_| invalid_data(
                    "File too large",
                ))?;

        // Read encrypted data.

        self.file.seek(
            SeekFrom::Start(entry.offset)
        )?;

        let mut encrypted = vec![0u8; encrypted_size];

        self.file.read_exact(&mut encrypted)?;

        // Authenticate and decrypt.

        let plaintext = decrypt_data(
            &self.key,
            &encrypted,
        )?;

        // Recreate directory structure.

        let output_path = Path::new(output_directory)
            .join(&entry.name);

        if let Some(parent) = output_path.parent() {
            fs::create_dir_all(parent)?;
        }

        // Write decrypted file.

        let mut output = File::create(output_path)?;

        output.write_all(&plaintext)?;

        output.sync_all()?;

        Ok(())
    }

    // --------------------------------------------------
    // EXTRACT ALL FILES
    // --------------------------------------------------

    pub fn extract_all(
        &mut self,
        output_directory: &str,
    ) -> io::Result<()> {

        let names: Vec<String> = self.files
            .iter()
            .map(|entry| entry.name.clone())
            .collect();

        for name in names {

            self.extract_file(
                &name,
                output_directory,
            )?;

            println!("Extracted: {}", name);
        }

        Ok(())
    }

    // --------------------------------------------------
    // REMOVE FILE
    // --------------------------------------------------

    pub fn remove_file(
        &mut self,
        name: &str,
    ) -> io::Result<()> {

        let index = self.files.iter()
            .position(|entry| entry.name == name)
            .ok_or_else(|| io::Error::new(
                io::ErrorKind::NotFound,
                "File not found",
            ))?;

        let entry = self.files.remove(index);

        clear_entry(
            &mut self.file,
            entry.slot,
        )?;

        release_block(
            &mut self.free_blocks,
            entry.offset,
            entry.size,
        );

        // Reclaim free space at physical end.

        loop {

            let file_size = self.file.metadata()?.len();

            let tail_index = self.free_blocks.iter()
                .position(|block| {
                    block.offset.checked_add(block.size)
                        == Some(file_size)
                });

            match tail_index {

                Some(index) => {

                    let block = self.free_blocks.remove(index);

                    self.file.set_len(block.offset)?;
                }

                None => break,
            }
        }

        self.save()
    }
}

pub fn read_container_title(
    path: &str,
) -> io::Result<String> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)?;

    if file.metadata()?.len() < HEADER_SIZE {
        return Err(invalid_data(
            "Incomplete container header",
        ));
    }

    let mut magic = [0u8; 8];
    file.read_exact(&mut magic)?;

    if &magic != MAGIC {
        return Err(invalid_data(
            "Invalid container",
        ));
    }

    let mut version = [0u8; 4];
    file.read_exact(&mut version)?;

    let mut title = [0u8; TITLE_SIZE];
    file.read_exact(&mut title)?;

    let end = title.iter()
        .position(|&byte| byte == 0)
        .unwrap_or(TITLE_SIZE);

    let title = std::str::from_utf8(
        &title[..end]
    ).map_err(|_| invalid_data(
        "Invalid archive title encoding",
    ))?;

    Ok(title.to_string())
}

// ==================================================
// MAIN
// ==================================================

fn main() -> io::Result<()> {
    let password = "MyVeryStrongContainerPassword";

    let container_path =
        "/Users/brad/Downloads/z/bla.container";

    // --------------------------------------------------
    // CREATE CONTAINER
    // --------------------------------------------------

    // --------------------------------------------------
    // REOPEN CONTAINER
    // --------------------------------------------------

    let mut container = Container::open(
        container_path,
        password,
    )?;

    println!("Container opened successfully!");

    // --------------------------------------------------
    // INSERT FILE WITH FOLDER STRUCTURE
    // --------------------------------------------------

    // --------------------------------------------------
    // CHECK FILE
    // --------------------------------------------------

    println!(
        "Before deletion: {}",
        container.file_exists("brad.fch"),
    );

    // --------------------------------------------------
    // REMOVE FILE
    // --------------------------------------------------

    println!(
        "After deletion: {}",
        container.file_exists("brad.fch"),
    );

    // --------------------------------------------------
    // EXTRACT EVERYTHING
    // --------------------------------------------------

    container.extract_all(
        "/Users/brad/Downloads/z/extracted",
    )?;

    println!("Finished!");

    Ok(())
    /*
    let password = "MyVeryStrongContainerPassword";

    let files = [
        "/Users/brad/Downloads/z/20123198.png",
        "/Users/brad/Downloads/z/brad.fch",
        "/Users/brad/Downloads/z/PXL_20260420_211702813.TS-000.jpg",
    ];

    let container_path =
        "/Users/brad/Downloads/z/bla.container";

    // --------------------------------------------------
    // CREATE CONTAINER
    // --------------------------------------------------

    create_container(
        container_path,
        &files,
        password,
    )?;

    // --------------------------------------------------
    // REOPEN CONTAINER
    // --------------------------------------------------

    let mut container = Container::open(
        container_path,
        password,
    )?;

    println!("Container opened successfully!");

    // --------------------------------------------------
    // INSERT FILE WITH FOLDER STRUCTURE
    // --------------------------------------------------

    container.insert(
        "/Users/brad/Downloads/z/index.html",
        "1/index.html",
    )?;

    // --------------------------------------------------
    // CHECK FILE
    // --------------------------------------------------

    println!(
        "Before deletion: {}",
        container.file_exists("brad.fch"),
    );

    // --------------------------------------------------
    // REMOVE FILE
    // --------------------------------------------------

    container.remove_file("brad.fch")?;

    println!(
        "After deletion: {}",
        container.file_exists("brad.fch"),
    );

    // --------------------------------------------------
    // EXTRACT EVERYTHING
    // --------------------------------------------------

    container.extract_all(
        "/Users/brad/Downloads/z/extracted",
    )?;

    println!("Finished!");

    Ok(())
    */
}
