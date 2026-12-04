//! BLAFS v2: an encrypted filesystem container with reusable data-record extents.
//!
//! Metadata records remain append-only. File data records can be reclaimed
//! after they are no longer referenced and reused by later writes. Reused data
//! records retain their physical span, allowing the append-log scanner to keep
//! walking the container without moving later records. The 256-byte header is
//! written only by `create` and is never modified.
//!
//! This remains a development foundation: metadata/journal records are not yet
//! compacted, allocation is whole-record, and random nonces do not offer a
//! mathematical no-reuse guarantee. See README.md.

use aes_gcm::{aead::{Aead, Payload}, Aes256Gcm, KeyInit, Nonce};
use argon2::{Algorithm, Argon2, Params, Version};
use rand::{Rng, RngExt};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    fs::{File, OpenOptions},
    future::Future,
    io::{self, Read, Seek, SeekFrom, Write},
    path::Path,
    pin::Pin,
    sync::{Arc, Mutex},
    task::{Context, Poll, Waker},
};
use zeroize::Zeroizing;

pub const HEADER_SIZE: usize = 256;
pub const DATA_CHUNK_SIZE: usize = 1024 * 1024;
const HEADER_MAGIC: &[u8; 8] = b"BLAFS002";
const HEADER_VERSION: u32 = 2;
const TITLE_LEN_OFFSET: usize = 72;
const TITLE_OFFSET: usize = 74;
pub const MAX_TITLE_BYTES: usize = 128;
const RECORD_MAGIC: &[u8; 4] = b"BLR1";
const RECORD_HEADER_SIZE: usize = 36;
const RECORD_DATA: u8 = 1;
const RECORD_META: u8 = 2;
const MAX_METADATA_RECORD_SIZE: u64 = 64 * 1024 * 1024;
const META_PUT: u8 = 1;
const META_DELETE: u8 = 2;
const META_MKDIR: u8 = 3;
const META_INIT: u8 = 4;
const DEFAULT_ARGON_MEMORY_KIB: u32 = 64 * 1024;
const DEFAULT_ARGON_ITERATIONS: u32 = 3;
const DEFAULT_ARGON_LANES: u32 = 1;

type FsResult<T> = Result<T, FsError>;

#[derive(Debug)]
pub enum FsError {
    Io(io::Error),
    InvalidHeader,
    UnsupportedVersion,
    AuthenticationFailed,
    InvalidPath,
    NotFound,
    AlreadyExists,
    InvalidFormat(&'static str),
    LockPoisoned,
    IntegerOverflow,
}

impl std::fmt::Display for FsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "I/O error: {e}"),
            Self::InvalidHeader => write!(f, "invalid BLAFS header"),
            Self::UnsupportedVersion => write!(f, "unsupported BLAFS version"),
            Self::AuthenticationFailed => write!(f, "wrong password or damaged data"),
            Self::InvalidPath => write!(f, "invalid container path"),
            Self::NotFound => write!(f, "file or directory not found"),
            Self::AlreadyExists => write!(f, "file or directory already exists"),
            Self::InvalidFormat(s) => write!(f, "invalid container format: {s}"),
            Self::LockPoisoned => write!(f, "filesystem lock poisoned"),
            Self::IntegerOverflow => write!(f, "integer overflow"),
        }
    }
}
impl std::error::Error for FsError {}
impl From<io::Error> for FsError { fn from(e: io::Error) -> Self { Self::Io(e) } }

#[derive(Clone, Debug)]
struct Extent {
    file_offset: u64,
    record_offset: u64,
    record_len: u64,
    data_len: u64,
}

#[derive(Clone, Debug)]
struct FileEntry {
    size: u64,
    extents: Vec<Extent>,
}

struct Inner {
    file: File,
    header: [u8; HEADER_SIZE],
    data_key: Zeroizing<[u8; 32]>,
    meta_key: Zeroizing<[u8; 32]>,
    files: HashMap<String, FileEntry>,
    directories: BTreeSet<String>,
    next_record_id: u64,
    // Physical DATA records discovered in the append log.
    data_records: BTreeMap<u64, u64>,
    // Unreferenced DATA records available for reuse (offset -> full record size).
    free_data: BTreeMap<u64, u64>,
}

/// Cloneable handle to one open container. Operations in this first version
/// are serialized by a mutex; reads and writes are safe from data races, but
/// are not yet parallel at the underlying file-handle level.
#[derive(Clone)]
pub struct FileSystem {
    inner: Arc<Mutex<Inner>>,
}

impl FileSystem {

    /// Create a container with a public title stored in the plaintext header.
    /// The title is visible to anyone who can read the container file.
    pub fn create<P: AsRef<Path>>(path: P, password: &str, title: &str) -> FsResult<Self> {
        if title.len() > MAX_TITLE_BYTES || title.as_bytes().contains(&0) {
            return Err(FsError::InvalidFormat("title must be at most 128 UTF-8 bytes and contain no NUL"));
        }
        let mut file = OpenOptions::new().read(true).write(true).create_new(true).open(path)?;
        file.lock()?; // OS-backed advisory exclusive lock; held until the file is dropped.
        let mut header = [0u8; HEADER_SIZE];
        header[0..8].copy_from_slice(HEADER_MAGIC);
        put_u32(&mut header, 8, HEADER_VERSION);
        put_u32(&mut header, 12, HEADER_SIZE as u32);

        let mut rng = rand::rng();
        let mut uuid = [0u8; 16];
        rand::rng().fill(&mut uuid);

        uuid[6] = (uuid[6] & 0x0F) | 0x40; // Version 4
        uuid[8] = (uuid[8] & 0x3F) | 0x80; // Variant 1

        header[16..32].copy_from_slice(&uuid);
        rng.fill(&mut header[32..48]); // Argon2 salt
        put_u32(&mut header, 48, DEFAULT_ARGON_MEMORY_KIB);
        put_u32(&mut header, 52, DEFAULT_ARGON_ITERATIONS);
        put_u32(&mut header, 56, DEFAULT_ARGON_LANES);
        put_u32(&mut header, 60, 0);
        let created = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default().as_secs();
        put_u64(&mut header, 64, created);
        header[TITLE_LEN_OFFSET..TITLE_LEN_OFFSET + 2].copy_from_slice(&(title.len() as u16).to_le_bytes());
        header[TITLE_OFFSET..TITLE_OFFSET + title.len()].copy_from_slice(title.as_bytes());
        // 202..256 is reserved and remains zero.

        // The only write to bytes 0..256 occurs here.
        file.write_all(&header)?;
        file.sync_all()?;
        let (data_key, meta_key) = derive_keys(password, &header)?;
        let mut directories = BTreeSet::new();
        directories.insert(String::new());
        let mut inner = Inner { file, header, data_key, meta_key, files: HashMap::new(), directories, next_record_id: 1, data_records: BTreeMap::new(), free_data: BTreeMap::new() };
        // An authenticated initialization record also lets us reject a wrong
        // password even when the filesystem contains no user files yet.
        append_record(&mut inner, RECORD_META, &[META_INIT])?;
        inner.file.sync_data()?;
        Ok(Self { inner: Arc::new(Mutex::new(inner)) })
    }

    /// Return the public title without decrypting any filesystem records.
    pub fn title(&self) -> FsResult<String> {
        decode_title(&self.lock()?.header)
    }

    /// Read the public title directly from disk without a password.
    pub fn read_title<P: AsRef<Path>>(path: P) -> FsResult<String> {
        let mut file = File::open(path)?;
        let mut header = [0u8; HEADER_SIZE];
        file.read_exact(&mut header)?;
        validate_header(&header)?;
        decode_title(&header)
    }

    /// Open an existing container and replay its committed metadata records.
    pub fn open<P: AsRef<Path>>(path: P, password: &str) -> FsResult<Self> {
        let mut file = OpenOptions::new().read(true).write(true).open(path)?;
        file.lock()?; // Prevent another process opening this container for writes.
        let mut header = [0u8; HEADER_SIZE];
        file.read_exact(&mut header)?;
        validate_header(&header)?;
        let (data_key, meta_key) = derive_keys(password, &header)?;
        let mut inner = Inner {
            file, header, data_key, meta_key, files: HashMap::new(), directories: BTreeSet::new(), next_record_id: 1,
            data_records: BTreeMap::new(), free_data: BTreeMap::new(),
        };
        inner.directories.insert(String::new());
        replay(&mut inner)?;
        Ok(Self { inner: Arc::new(Mutex::new(inner)) })
    }

    /// Replace a file's contents. Live records use copy-on-write; obsolete records are reusable.
    pub fn write_file(&self, path: &str, data: &[u8]) -> FsResult<()> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        rebuild_free_space(&mut inner)?;
        ensure_parent_directories(&inner, &path)?;
        let mut extents = Vec::new();
        let mut file_offset = 0u64;
        for chunk in data.chunks(DATA_CHUNK_SIZE) {
            let (record_offset, record_len) = append_data_record(&mut inner, chunk)?;
            extents.push(Extent { file_offset, record_offset, record_len, data_len: chunk.len() as u64 });
            file_offset = file_offset.checked_add(chunk.len() as u64).ok_or(FsError::IntegerOverflow)?;
        }
        let entry = FileEntry { size: data.len() as u64, extents };
        append_metadata_put(&mut inner, &path, &entry)?;
        inner.files.insert(path, entry);
        rebuild_free_space(&mut inner)?;
        Ok(())
    }

    /// Replace a byte range without rewriting unaffected data chunks.
    /// Gaps between the old EOF and `offset` are sparse and read as zeroes.
    pub fn write_range(&self, path: &str, offset: u64, data: &[u8]) -> FsResult<()> {
        if data.is_empty() { return Ok(()); }
        let path = normalize_path(path)?;
        let write_end = offset.checked_add(data.len() as u64).ok_or(FsError::IntegerOverflow)?;
        let mut inner = self.lock()?;
        rebuild_free_space(&mut inner)?;
        ensure_parent_directories(&inner, &path)?;
        let old = inner.files.get(&path).cloned().unwrap_or(FileEntry { size: 0, extents: Vec::new() });
        let mut replacement = Vec::new();

        // Preserve non-overlapping extents. For partially overlapped extents,
        // rewrite only their surviving prefix/suffix into new encrypted records.
        for extent in &old.extents {
            let extent_end = extent.file_offset.checked_add(extent.data_len).ok_or(FsError::IntegerOverflow)?;
            if extent_end <= offset || extent.file_offset >= write_end {
                replacement.push(extent.clone());
                continue;
            }
            let (_, plaintext, actual_len) = read_record(&mut inner, extent.record_offset)?;
            if actual_len != extent.record_len || (plaintext.len() as u64) < extent.data_len {
                return Err(FsError::InvalidFormat("extent does not match data record"));
            }
            let plaintext = &plaintext[..usize::try_from(extent.data_len).map_err(|_| FsError::IntegerOverflow)?];
            if extent.file_offset < offset {
                let keep = usize::try_from(offset - extent.file_offset).map_err(|_| FsError::IntegerOverflow)?;
                let (record_offset, record_len) = append_data_record(&mut inner, &plaintext[..keep])?;
                replacement.push(Extent { file_offset: extent.file_offset, record_offset, record_len, data_len: keep as u64 });
            }
            if extent_end > write_end {
                let skip = usize::try_from(write_end - extent.file_offset).map_err(|_| FsError::IntegerOverflow)?;
                let suffix = &plaintext[skip..];
                let (record_offset, record_len) = append_data_record(&mut inner, suffix)?;
                replacement.push(Extent { file_offset: write_end, record_offset, record_len, data_len: suffix.len() as u64 });
            }
        }

        // Add new data as independently authenticated chunks.
        for (index, chunk) in data.chunks(DATA_CHUNK_SIZE).enumerate() {
            let chunk_offset = offset.checked_add((index * DATA_CHUNK_SIZE) as u64).ok_or(FsError::IntegerOverflow)?;
            let (record_offset, record_len) = append_data_record(&mut inner, chunk)?;
            replacement.push(Extent { file_offset: chunk_offset, record_offset, record_len, data_len: chunk.len() as u64 });
        }
        replacement.sort_by_key(|e| e.file_offset);
        let entry = FileEntry { size: old.size.max(write_end), extents: replacement };
        append_metadata_put(&mut inner, &path, &entry)?;
        inner.files.insert(path, entry);
        rebuild_free_space(&mut inner)?;
        Ok(())
    }

    pub fn write_file_from_disk<P: AsRef<Path>>(
        &self,
        source: P,
        path: &str,
    ) -> FsResult<()> {
        let path = normalize_path(path)?;
        let mut source = File::open(source)?;

        let mut inner = self.lock()?;

        rebuild_free_space(&mut inner)?;
        ensure_parent_directories(&inner, &path)?;

        if inner.directories.contains(&path) {
            return Err(FsError::AlreadyExists);
        }

        let mut buffer = Zeroizing::new(vec![0u8; DATA_CHUNK_SIZE]);
        let mut extents = Vec::new();
        let mut file_offset = 0u64;

        loop {
            let mut amount = 0;

            while amount < buffer.len() {
                match source.read(&mut buffer[amount..]) {
                    Ok(0) => break,
                    Ok(n) => amount += n,
                    Err(e) if e.kind() == io::ErrorKind::Interrupted => {
                        continue;
                    }
                    Err(e) => return Err(e.into()),
                }
            }

            if amount == 0 {
                break;
            }

            let (record_offset, record_len) =
                append_data_record(&mut inner, &buffer[..amount])?;

            extents.push(Extent {
                file_offset,
                record_offset,
                record_len,
                data_len: amount as u64,
            });

            file_offset = file_offset
                .checked_add(amount as u64)
                .ok_or(FsError::IntegerOverflow)?;
        }

        let entry = FileEntry {
            size: file_offset,
            extents,
        };

        append_metadata_put(&mut inner, &path, &entry)?;

        inner.files.insert(path, entry);

        rebuild_free_space(&mut inner)?;

        Ok(())
    }

    /// Append bytes to an existing file (or create it if absent).
    pub fn append_file(&self, path: &str, data: &[u8]) -> FsResult<()> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        rebuild_free_space(&mut inner)?;
        ensure_parent_directories(&inner, &path)?;
        let mut entry = inner.files.get(&path).cloned().unwrap_or(FileEntry { size: 0, extents: Vec::new() });
        let mut file_offset = entry.size;
        for chunk in data.chunks(DATA_CHUNK_SIZE) {
            let (record_offset, record_len) = append_data_record(&mut inner, chunk)?;
            entry.extents.push(Extent { file_offset, record_offset, record_len, data_len: chunk.len() as u64 });
            file_offset = file_offset.checked_add(chunk.len() as u64).ok_or(FsError::IntegerOverflow)?;
        }
        entry.size = file_offset;
        append_metadata_put(&mut inner, &path, &entry)?;
        inner.files.insert(path, entry);
        rebuild_free_space(&mut inner)?;
        Ok(())
    }

    /// Read the entire file into memory. Use read_range for large files.
    pub fn read_file(&self, path: &str) -> FsResult<Vec<u8>> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        let entry = inner.files.get(&path).cloned().ok_or(FsError::NotFound)?;
        let capacity = usize::try_from(entry.size).map_err(|_| FsError::IntegerOverflow)?;
        let mut output = vec![0u8; capacity];
        read_entry_range(&mut inner, &entry, 0, &mut output)?;
        Ok(output)
    }

    pub fn extract_file<P: AsRef<Path>>(
        &self,
        path: &str,
        destination: P,
    ) -> FsResult<()> {
        let path = normalize_path(path)?;
        let destination = destination.as_ref();

        let mut inner = self.lock()?;

        let entry = inner.files
            .get(&path)
            .cloned()
            .ok_or(FsError::NotFound)?;

        // Create destination parent directories if necessary.
        if let Some(parent) = destination.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }

        // Do not accidentally overwrite an existing disk file.
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)?;

        let result = (|| -> FsResult<()> {
            for extent in &entry.extents {
                let (record_type, plaintext, record_len) =
                    read_record(&mut inner, extent.record_offset)?;

                let plaintext = Zeroizing::new(plaintext);

                if record_type != RECORD_DATA
                    || record_len != extent.record_len
                    || (plaintext.len() as u64) < extent.data_len
                {
                    return Err(FsError::InvalidFormat(
                        "extent does not match data record",
                    ));
                }

                let data_len = usize::try_from(extent.data_len)
                    .map_err(|_| FsError::IntegerOverflow)?;

                output.seek(SeekFrom::Start(extent.file_offset))?;
                output.write_all(&plaintext[..data_len])?;
            }

            // Preserve the logical file size, including sparse regions.
            output.set_len(entry.size)?;
            output.sync_all()?;

            Ok(())
        })();

        drop(output);

        // Remove partially extracted files on failure.
        if result.is_err() {
            let _ = std::fs::remove_file(destination);
        }

        result
    }

    pub fn file_exists(&self, path: &str) -> FsResult<bool> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        Ok(inner.files.contains_key(&path))
    }

    pub fn directory_exists(&self, path: &str) -> FsResult<bool> {
        let path = if path.is_empty() || path == "/" {
            String::new()
        } else {
            normalize_path(path)?
        };

        let inner = self.lock()?;

        Ok(inner.directories.contains(&path))
    }

    /// Read up to `buffer.len()` bytes starting at a logical file offset.
    /// Returns the number of bytes read; EOF returns zero.
    pub fn read_range(&self, path: &str, offset: u64, buffer: &mut [u8]) -> FsResult<usize> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        let entry = inner.files.get(&path).cloned().ok_or(FsError::NotFound)?;
        if offset >= entry.size || buffer.is_empty() { return Ok(0); }
        let amount = (entry.size - offset).min(buffer.len() as u64) as usize;
        read_entry_range(&mut inner, &entry, offset, &mut buffer[..amount])?;
        Ok(amount)
    }

    /// Delete a file by appending an authenticated tombstone.
    pub fn delete_file(&self, path: &str) -> FsResult<()> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        if !inner.files.contains_key(&path) { return Err(FsError::NotFound); }
        let mut payload = vec![META_DELETE];
        put_string(&mut payload, &path)?;
        append_record(&mut inner, RECORD_META, &payload)?;
        inner.file.sync_data()?;
        inner.files.remove(&path);
        rebuild_free_space(&mut inner)?;
        Ok(())
    }

    /// Create a directory. Parent directories must already exist.
    pub fn create_directory(&self, path: &str) -> FsResult<()> {
        let path = normalize_path(path)?;
        let mut inner = self.lock()?;
        if inner.directories.contains(&path) || inner.files.contains_key(&path) { return Err(FsError::AlreadyExists); }
        ensure_parent_directories(&inner, &path)?;
        let mut payload = vec![META_MKDIR];
        put_string(&mut payload, &path)?;
        append_record(&mut inner, RECORD_META, &payload)?;
        inner.file.sync_data()?;
        inner.directories.insert(path);
        Ok(())
    }

    /// List immediate child names in a directory (files and directories).
    pub fn list_directory(&self, path: &str) -> FsResult<Vec<String>> {
        let path = if path.is_empty() || path == "/" { String::new() } else { normalize_path(path)? };
        let inner = self.lock()?;
        if !inner.directories.contains(&path) { return Err(FsError::NotFound); }
        let prefix = if path.is_empty() { String::new() } else { format!("{path}/") };
        let mut names = BTreeSet::new();
        for name in inner.files.keys().chain(inner.directories.iter()) {
            if name.is_empty() || !name.starts_with(&prefix) { continue; }
            let rest = &name[prefix.len()..];
            if !rest.is_empty() { names.insert(rest.split('/').next().unwrap().to_string()); }
        }
        Ok(names.into_iter().collect())
    }

    pub fn file_size(&self, path: &str) -> FsResult<u64> {
        let path = normalize_path(path)?;
        let inner = self.lock()?;
        Ok(inner.files.get(&path).ok_or(FsError::NotFound)?.size)
    }

    /// Bytes held by obsolete DATA records that can be reused by later writes.
    /// This excludes append-only metadata/journal records.
    pub fn reusable_space_bytes(&self) -> FsResult<u64> {
        let inner = self.lock()?;
        inner.free_data.values().try_fold(0u64, |sum, n| sum.checked_add(*n).ok_or(FsError::IntegerOverflow))
    }

    /// Async-facing read. Disk work runs on a standard-library worker thread.
    pub fn read_file_async(&self, path: String) -> impl Future<Output = FsResult<Vec<u8>>> + Send + 'static {
        let fs = self.clone();
        spawn_blocking(move || fs.read_file(&path))
    }

    /// Async-facing write. The input is owned so it can move to the worker.
    pub fn write_file_async(&self, path: String, data: Vec<u8>) -> impl Future<Output = FsResult<()>> + Send + 'static {
        let fs = self.clone();
        spawn_blocking(move || fs.write_file(&path, &data))
    }

    pub fn append_file_async(&self, path: String, data: Vec<u8>) -> impl Future<Output = FsResult<()>> + Send + 'static {
        let fs = self.clone();
        spawn_blocking(move || fs.append_file(&path, &data))
    }

    pub fn write_range_async(&self, path: String, offset: u64, data: Vec<u8>) -> impl Future<Output = FsResult<()>> + Send + 'static {
        let fs = self.clone();
        spawn_blocking(move || fs.write_range(&path, offset, &data))
    }

    pub fn write_file_from_disk_async<P>(
        &self,
        source: P,
        path: String,
    ) -> impl Future<Output = FsResult<()>> + Send + 'static
    where
        P: AsRef<Path>,
    {
        let fs = self.clone();
        let source = source.as_ref().to_path_buf();

        spawn_blocking(move || {
            fs.write_file_from_disk(source, &path)
        })
    }

    pub fn extract_file_async<P>(
        &self,
        path: String,
        destination: P,
    ) -> impl Future<Output = FsResult<()>> + Send + 'static
    where
        P: AsRef<Path>,
    {
        let fs = self.clone();
        let destination = destination.as_ref().to_path_buf();

        spawn_blocking(move || {
            fs.extract_file(&path, destination)
        })
    }

    pub fn delete_file_async(&self, path: String) -> impl Future<Output = FsResult<()>> + Send + 'static {
        let fs = self.clone();
        spawn_blocking(move || fs.delete_file(&path))
    }

    fn lock(&self) -> FsResult<std::sync::MutexGuard<'_, Inner>> {
        self.inner.lock().map_err(|_| FsError::LockPoisoned)
    }
}

fn derive_keys(password: &str, header: &[u8; HEADER_SIZE]) -> FsResult<(Zeroizing<[u8; 32]>, Zeroizing<[u8; 32]>)> {
    let memory = get_u32(header, 48);
    let iterations = get_u32(header, 52);
    let lanes = get_u32(header, 56);
    // Bound hostile/corrupt KDF settings before allocating memory.
    if memory < 8 * 1024 || memory > 256 * 1024 || iterations == 0 || iterations > 10 || lanes == 0 || lanes > 8 {
        return Err(FsError::InvalidHeader);
    }
    let params = Params::new(memory, iterations, lanes, Some(32)).map_err(|_| FsError::InvalidHeader)?;
    let argon = Argon2::new(Algorithm::Argon2id, Version::V0x13, params);
    let mut data_key = Zeroizing::new([0u8; 32]);
    let mut meta_key = Zeroizing::new([0u8; 32]);
    argon.hash_password_into(password.as_bytes(), &header[32..48], &mut data_key[..])
        .map_err(|_| FsError::AuthenticationFailed)?;
    // Domain-separated salt for metadata encryption. This prevents using the
    // same AES-GCM key for data and namespace/journal records.
    let mut meta_salt = [0u8; 16];
    meta_salt.copy_from_slice(&header[32..48]);
    for (dst, src) in meta_salt.iter_mut().zip(*b"BLAFS-META-V2!!!") { *dst ^= src; }
    argon.hash_password_into(password.as_bytes(), &meta_salt, &mut meta_key[..])
        .map_err(|_| FsError::AuthenticationFailed)?;
    Ok((data_key, meta_key))
}

fn decode_title(header: &[u8; HEADER_SIZE]) -> FsResult<String> {
    let len = u16::from_le_bytes(header[TITLE_LEN_OFFSET..TITLE_LEN_OFFSET + 2].try_into().unwrap()) as usize;
    if len > MAX_TITLE_BYTES { return Err(FsError::InvalidHeader); }
    std::str::from_utf8(&header[TITLE_OFFSET..TITLE_OFFSET + len])
        .map(str::to_owned)
        .map_err(|_| FsError::InvalidHeader)
}

fn validate_header(header: &[u8; HEADER_SIZE]) -> FsResult<()> {
    if &header[0..8] != HEADER_MAGIC || get_u32(header, 12) != HEADER_SIZE as u32 { return Err(FsError::InvalidHeader); }
    if get_u32(header, 8) != HEADER_VERSION { return Err(FsError::UnsupportedVersion); }
    let _ = decode_title(header)?;
    if header[202..].iter().any(|b| *b != 0) { return Err(FsError::InvalidHeader); }
    Ok(())
}

// Rebuild the in-memory free list from the authoritative namespace. Every DATA
// record not referenced by a live file is reusable. This is also how open()
// recovers space after a crash between committing a delete and rebuilding RAM.
fn rebuild_free_space(inner: &mut Inner) -> FsResult<()> {
    let mut live = BTreeMap::<u64, u64>::new();
    for entry in inner.files.values() {
        for extent in &entry.extents {
            let stored_len = inner.data_records.get(&extent.record_offset)
                .copied().ok_or(FsError::InvalidFormat("extent references missing data record"))?;
            if stored_len != extent.record_len {
                return Err(FsError::InvalidFormat("extent record length mismatch"));
            }
            live.insert(extent.record_offset, stored_len);
        }
    }
    inner.free_data.clear();
    for (&offset, &len) in &inner.data_records {
        if !live.contains_key(&offset) {
            inner.free_data.insert(offset, len);
        }
    }
    Ok(())
}

// Allocate a data record from the smallest free record that can hold it.
// Reused records keep their original physical length, so the append-log scanner
// can still step over them without changing any later record offsets. The
// plaintext is zero-padded to the old record's capacity; FileEntry::Extent::data_len
// remains the logical length exposed to callers.
fn append_data_record(inner: &mut Inner, plaintext: &[u8]) -> FsResult<(u64, u64)> {
    if plaintext.is_empty() {
        return Err(FsError::InvalidFormat("empty data records are not allocated"));
    }
    let needed = u64::try_from(plaintext.len()).map_err(|_| FsError::IntegerOverflow)?;
    let candidate = inner.free_data.iter()
        .filter_map(|(&offset, &record_len)| {
            let capacity = record_len.checked_sub(RECORD_HEADER_SIZE as u64 + 16)?;
            (capacity >= needed).then_some((capacity, offset, record_len))
        })
        .min_by_key(|(capacity, _, _)| *capacity);

    if let Some((capacity, offset, record_len)) = candidate {
        let prefix = {
            inner.file.seek(SeekFrom::Start(offset))?;
            let mut prefix = [0u8; RECORD_HEADER_SIZE];
            inner.file.read_exact(&mut prefix)?;
            if &prefix[0..4] != RECORD_MAGIC || prefix[4] != RECORD_DATA {
                return Err(FsError::InvalidFormat("reusable record header"));
            }
            let old_cipher_len = u64::from_le_bytes(prefix[28..36].try_into().unwrap());
            if old_cipher_len + RECORD_HEADER_SIZE as u64 != record_len {
                return Err(FsError::InvalidFormat("reusable record size"));
            }
            prefix
        };

        let padded_len = usize::try_from(capacity).map_err(|_| FsError::IntegerOverflow)?;
        let mut padded = vec![0u8; padded_len];
        padded[..plaintext.len()].copy_from_slice(plaintext);
        let mut new_prefix = prefix;
        let mut nonce_bytes = [0u8; 12];
        rand::rng().fill(&mut nonce_bytes);
        new_prefix[16..28].copy_from_slice(&nonce_bytes);

        let cipher = Aes256Gcm::new_from_slice(&inner.data_key[..]).map_err(|_| FsError::AuthenticationFailed)?;
        let mut aad = Vec::with_capacity(HEADER_SIZE + RECORD_HEADER_SIZE);
        aad.extend_from_slice(&inner.header);
        aad.extend_from_slice(&new_prefix);
        let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce_bytes), Payload { msg: &padded, aad: &aad })
            .map_err(|_| FsError::AuthenticationFailed)?;
        if ciphertext.len() as u64 != u64::from_le_bytes(new_prefix[28..36].try_into().unwrap()) {
            return Err(FsError::InvalidFormat("reused record capacity mismatch"));
        }

        // The record is already free and therefore unreachable from committed
        // metadata. Write ciphertext first and the new nonce-bearing prefix last.
        // A crash before the following metadata commit leaves an unreferenced
        // record, which replay will simply classify as free again.
        inner.file.seek(SeekFrom::Start(offset + RECORD_HEADER_SIZE as u64))?;
        inner.file.write_all(&ciphertext)?;
        inner.file.sync_data()?;
        inner.file.seek(SeekFrom::Start(offset + 16))?;
        inner.file.write_all(&nonce_bytes)?;
        inner.file.sync_data()?;

        inner.free_data.remove(&offset);
        let _ = capacity;
        Ok((offset, record_len))
    } else {
        let (offset, record_len) = append_record(inner, RECORD_DATA, plaintext)?;
        inner.data_records.insert(offset, record_len);
        Ok((offset, record_len))
    }
}

fn append_record(inner: &mut Inner, record_type: u8, plaintext: &[u8]) -> FsResult<(u64, u64)> {
    let cipher = Aes256Gcm::new_from_slice(if record_type == RECORD_META { &inner.meta_key[..] } else { &inner.data_key[..] }).map_err(|_| FsError::AuthenticationFailed)?;
    let mut nonce_bytes = [0u8; 12];
    rand::rng().fill(&mut nonce_bytes);
    let id = inner.next_record_id;
    inner.next_record_id = inner.next_record_id.checked_add(1).ok_or(FsError::IntegerOverflow)?;
    let cipher_len = plaintext.len().checked_add(16).ok_or(FsError::IntegerOverflow)?;
    let cipher_len_u64 = u64::try_from(cipher_len).map_err(|_| FsError::IntegerOverflow)?;
    let mut prefix = [0u8; RECORD_HEADER_SIZE];
    prefix[0..4].copy_from_slice(RECORD_MAGIC);
    prefix[4] = record_type;
    prefix[8..16].copy_from_slice(&id.to_le_bytes());
    prefix[16..28].copy_from_slice(&nonce_bytes);
    prefix[28..36].copy_from_slice(&cipher_len_u64.to_le_bytes());
    let mut aad = Vec::with_capacity(HEADER_SIZE + RECORD_HEADER_SIZE);
    aad.extend_from_slice(&inner.header);
    aad.extend_from_slice(&prefix);
    let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce_bytes), Payload { msg: plaintext, aad: &aad })
        .map_err(|_| FsError::AuthenticationFailed)?;
    let offset = inner.file.seek(SeekFrom::End(0))?;
    inner.file.write_all(&prefix)?;
    inner.file.write_all(&ciphertext)?;
    let total = (RECORD_HEADER_SIZE as u64).checked_add(ciphertext.len() as u64).ok_or(FsError::IntegerOverflow)?;
    Ok((offset, total))
}

fn read_record(inner: &mut Inner, offset: u64) -> FsResult<(u8, Vec<u8>, u64)> {
    inner.file.seek(SeekFrom::Start(offset))?;
    let mut prefix = [0u8; RECORD_HEADER_SIZE];
    inner.file.read_exact(&mut prefix)?;
    if &prefix[0..4] != RECORD_MAGIC { return Err(FsError::InvalidFormat("record magic")); }
    let record_type = prefix[4];
    if record_type != RECORD_DATA && record_type != RECORD_META {
        return Err(FsError::InvalidFormat("unknown record type"));
    }
    if prefix[5..8].iter().any(|b| *b != 0) {
        return Err(FsError::InvalidFormat("record reserved bytes"));
    }
    let cipher_len = u64::from_le_bytes(prefix[28..36].try_into().unwrap());
    let max_len = if record_type == RECORD_META { MAX_METADATA_RECORD_SIZE } else { DATA_CHUNK_SIZE as u64 + 16 };
    if cipher_len < 16 || cipher_len > max_len { return Err(FsError::InvalidFormat("record length")); }
    let cipher_len_usize = usize::try_from(cipher_len).map_err(|_| FsError::IntegerOverflow)?;
    let mut ciphertext = vec![0u8; cipher_len_usize];
    inner.file.read_exact(&mut ciphertext)?;
    let mut aad = Vec::with_capacity(HEADER_SIZE + RECORD_HEADER_SIZE);
    aad.extend_from_slice(&inner.header);
    aad.extend_from_slice(&prefix);
    let cipher = Aes256Gcm::new_from_slice(if record_type == RECORD_META { &inner.meta_key[..] } else { &inner.data_key[..] }).map_err(|_| FsError::AuthenticationFailed)?;
    let plaintext = cipher.decrypt(Nonce::from_slice(&prefix[16..28]), Payload { msg: &ciphertext, aad: &aad })
        .map_err(|_| FsError::AuthenticationFailed)?;
    Ok((record_type, plaintext, RECORD_HEADER_SIZE as u64 + cipher_len))
}

fn append_metadata_put(inner: &mut Inner, path: &str, entry: &FileEntry) -> FsResult<()> {
    let mut payload = vec![META_PUT];
    put_string(&mut payload, path)?;
    payload.extend_from_slice(&entry.size.to_le_bytes());
    payload.extend_from_slice(&(u32::try_from(entry.extents.len()).map_err(|_| FsError::IntegerOverflow)?).to_le_bytes());
    for e in &entry.extents {
        payload.extend_from_slice(&e.file_offset.to_le_bytes());
        payload.extend_from_slice(&e.record_offset.to_le_bytes());
        payload.extend_from_slice(&e.record_len.to_le_bytes());
        payload.extend_from_slice(&e.data_len.to_le_bytes());
    }
    append_record(inner, RECORD_META, &payload)?;
    // Commit point: data and metadata bytes must reach the OS before the
    // in-memory namespace is changed. sync_data asks the OS to flush contents.
    inner.file.sync_data()?;
    Ok(())
}

fn replay(inner: &mut Inner) -> FsResult<()> {
    let file_len = inner.file.metadata()?.len();
    let mut offset = HEADER_SIZE as u64;
    let mut saw_metadata = false;
    while offset < file_len {
        let remaining = file_len - offset;
        // A partial final prefix can only be an interrupted append. It is safe
        // to discard because no complete record header exists to reference it.
        if remaining < RECORD_HEADER_SIZE as u64 { break; }
        inner.file.seek(SeekFrom::Start(offset))?;
        let mut prefix = [0u8; RECORD_HEADER_SIZE];
        inner.file.read_exact(&mut prefix)?;
        if &prefix[0..4] != RECORD_MAGIC { return Err(FsError::InvalidFormat("record magic during replay")); }
        if prefix[5..8].iter().any(|b| *b != 0) { return Err(FsError::InvalidFormat("record reserved bytes")); }
        let record_type = prefix[4];
        let max_cipher_len = match record_type {
            RECORD_META => MAX_METADATA_RECORD_SIZE,
            RECORD_DATA => DATA_CHUNK_SIZE as u64 + 16,
            _ => return Err(FsError::InvalidFormat("unknown record type")),
        };
        let cipher_len = u64::from_le_bytes(prefix[28..36].try_into().unwrap());
        if cipher_len < 16 || cipher_len > max_cipher_len {
            return Err(FsError::InvalidFormat("record length during replay"));
        }
        let total = (RECORD_HEADER_SIZE as u64).checked_add(cipher_len).ok_or(FsError::IntegerOverflow)?;
        let record_end = offset.checked_add(total).ok_or(FsError::IntegerOverflow)?;
        // Do not silently truncate a complete but malformed record header whose
        // claimed ciphertext extends beyond EOF. It may be corruption/tampering,
        // not a harmless short prefix.
        if record_end > file_len {
            return Err(FsError::InvalidFormat("incomplete record ciphertext"));
        }
        let id = u64::from_le_bytes(prefix[8..16].try_into().unwrap());
        if id == 0 { return Err(FsError::InvalidFormat("zero record id")); }
        inner.next_record_id = inner.next_record_id.max(id.saturating_add(1));
        if record_type == RECORD_META {
            let (_, payload, _) = read_record(inner, offset)?;
            apply_metadata(inner, &payload)?;
            saw_metadata = true;
        } else {
            inner.data_records.insert(offset, total);
        }
        offset = record_end;
    }
    // Only an incomplete trailing prefix is discarded. Full headers with bad
    // lengths or incomplete ciphertext are rejected above rather than truncated.
    if offset < file_len { inner.file.set_len(offset)?; }
    if !saw_metadata { return Err(FsError::InvalidFormat("missing authenticated initialization record")); }
    inner.file.seek(SeekFrom::End(0))?;
    rebuild_free_space(inner)?;
    Ok(())
}

fn apply_metadata(inner: &mut Inner, payload: &[u8]) -> FsResult<()> {
    let mut c = Cursor::new(payload);
    let kind = c.u8()?;
    if kind == META_INIT {
        if !c.is_empty() { return Err(FsError::InvalidFormat("initialization record")); }
        return Ok(());
    }
    let path = normalize_path(&c.string()?)?;
    match kind {
        META_DELETE => { inner.files.remove(&path); }
        META_MKDIR => { inner.directories.insert(path); }
        META_PUT => {
            let size = c.u64()?;
            let count = c.u32()? as usize;
            if count > 10_000_000 { return Err(FsError::InvalidFormat("too many extents")); }
            let mut extents = Vec::with_capacity(count);
            for _ in 0..count {
                extents.push(Extent { file_offset: c.u64()?, record_offset: c.u64()?, record_len: c.u64()?, data_len: c.u64()? });
            }
            inner.files.insert(path, FileEntry { size, extents });
        }
        _ => return Err(FsError::InvalidFormat("metadata operation")),
    }
    if !c.is_empty() { return Err(FsError::InvalidFormat("metadata trailing bytes")); }
    Ok(())
}

fn read_entry_range(inner: &mut Inner, entry: &FileEntry, offset: u64, output: &mut [u8]) -> FsResult<()> {
    let end = offset.checked_add(output.len() as u64).ok_or(FsError::IntegerOverflow)?;
    for extent in &entry.extents {
        let extent_end = extent.file_offset.checked_add(extent.data_len).ok_or(FsError::IntegerOverflow)?;
        let start = offset.max(extent.file_offset);
        let stop = end.min(extent_end);
        if start >= stop { continue; }
        let (_, plaintext, actual_record_len) = read_record(inner, extent.record_offset)?;
        if actual_record_len != extent.record_len || (plaintext.len() as u64) < extent.data_len {
            return Err(FsError::InvalidFormat("extent does not match data record"));
        }
        let source_start = usize::try_from(start - extent.file_offset).map_err(|_| FsError::IntegerOverflow)?;
        let target_start = usize::try_from(start - offset).map_err(|_| FsError::IntegerOverflow)?;
        let length = usize::try_from(stop - start).map_err(|_| FsError::IntegerOverflow)?;
        output[target_start..target_start + length].copy_from_slice(&plaintext[source_start..source_start + length]);
    }
    Ok(())
}

fn normalize_path(path: &str) -> FsResult<String> {
    let p = path.replace('\\', "/");
    let p = p.trim_matches('/');
    if p.is_empty() { return Err(FsError::InvalidPath); }
    let mut parts = Vec::new();
    for part in p.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.as_bytes().contains(&0) { return Err(FsError::InvalidPath); }
        parts.push(part);
    }
    Ok(parts.join("/"))
}

fn ensure_parent_directories(inner: &Inner, path: &str) -> FsResult<()> {
    if let Some((parent, _)) = path.rsplit_once('/') {
        if !inner.directories.contains(parent) { return Err(FsError::NotFound); }
    }
    Ok(())
}

fn put_string(out: &mut Vec<u8>, value: &str) -> FsResult<()> {
    let len = u32::try_from(value.len()).map_err(|_| FsError::IntegerOverflow)?;
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(value.as_bytes());
    Ok(())
}
fn put_u32(buf: &mut [u8], offset: usize, value: u32) { buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes()); }
fn put_u64(buf: &mut [u8], offset: usize, value: u64) { buf[offset..offset + 8].copy_from_slice(&value.to_le_bytes()); }
fn get_u32(buf: &[u8], offset: usize) -> u32 { u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap()) }

struct Cursor<'a> { bytes: &'a [u8], pos: usize }
impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self { Self { bytes, pos: 0 } }
    fn take(&mut self, n: usize) -> FsResult<&'a [u8]> {
        let end = self.pos.checked_add(n).ok_or(FsError::IntegerOverflow)?;
        if end > self.bytes.len() { return Err(FsError::InvalidFormat("truncated metadata")); }
        let out = &self.bytes[self.pos..end]; self.pos = end; Ok(out)
    }
    fn u8(&mut self) -> FsResult<u8> { Ok(self.take(1)?[0]) }
    fn u32(&mut self) -> FsResult<u32> { Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap())) }
    fn u64(&mut self) -> FsResult<u64> { Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap())) }
    fn string(&mut self) -> FsResult<String> {
        let len = self.u32()? as usize;
        String::from_utf8(self.take(len)?.to_vec()).map_err(|_| FsError::InvalidFormat("path UTF-8"))
    }
    fn is_empty(&self) -> bool { self.pos == self.bytes.len() }
}

struct SharedResult<T> { result: Option<FsResult<T>>, waker: Option<Waker> }
struct Blocking<T> { shared: Arc<Mutex<SharedResult<T>>> }
impl<T> Future for Blocking<T> {
    type Output = FsResult<T>;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut state = match self.shared.lock() { Ok(s) => s, Err(_) => return Poll::Ready(Err(FsError::LockPoisoned)) };
        if let Some(result) = state.result.take() { Poll::Ready(result) }
        else { state.waker = Some(cx.waker().clone()); Poll::Pending }
    }
}
fn spawn_blocking<T, F>(work: F) -> Blocking<T>
where T: Send + 'static, F: FnOnce() -> FsResult<T> + Send + 'static {
    let shared = Arc::new(Mutex::new(SharedResult { result: None, waker: None }));
    let worker_shared = shared.clone();
    std::thread::spawn(move || {
        let result = work();
        if let Ok(mut state) = worker_shared.lock() {
            state.result = Some(result);
            if let Some(waker) = state.waker.take() { waker.wake(); }
        }
    });
    Blocking { shared }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn temp_path(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("blafs-{}-{}", std::process::id(), name))
    }
    #[test]
    fn plaintext_title_is_readable_without_password() {
        let path = temp_path("title.container"); let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "password", "My Private Media").unwrap();
        assert_eq!(fs.title().unwrap(), "My Private Media");
        drop(fs);
        assert_eq!(FileSystem::read_title(&path).unwrap(), "My Private Media");
        let fs = FileSystem::open(&path, "password").unwrap();
        assert_eq!(fs.title().unwrap(), "My Private Media");
        drop(fs); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn changing_plaintext_title_invalidates_record_authentication() {
        let path = temp_path("title-tamper.container"); let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "password", "Original").unwrap();
        fs.create_directory("docs").unwrap();
        drop(fs);
        let mut file = OpenOptions::new().write(true).open(&path).unwrap();
        file.seek(SeekFrom::Start(TITLE_OFFSET as u64)).unwrap();
        file.write_all(b"X").unwrap();
        file.sync_all().unwrap();
        assert!(matches!(FileSystem::open(&path, "password"), Err(FsError::AuthenticationFailed)));
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn title_length_is_checked_in_utf8_bytes() {
        let path = temp_path("title-too-long.container"); let _ = std::fs::remove_file(&path);
        let title = "é".repeat(65);
        assert!(FileSystem::create(&path, "password", &title).is_err());
        assert!(!path.exists());
    }

    #[test]
    fn create_write_read_reopen_append_delete() {
        let path = temp_path("basic.container"); let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "correct horse battery staple", "test").unwrap();
        fs.create_directory("media").unwrap();
        fs.write_file("media/a.bin", b"hello").unwrap();
        fs.append_file("media/a.bin", b" world").unwrap();
        assert_eq!(fs.read_file("media/a.bin").unwrap(), b"hello world");
        drop(fs);
        let fs = FileSystem::open(&path, "correct horse battery staple").unwrap();
        assert_eq!(fs.read_file("media/a.bin").unwrap(), b"hello world");
        assert_eq!(fs.list_directory("media").unwrap(), vec!["a.bin"]);
        fs.delete_file("media/a.bin").unwrap();
        assert!(matches!(fs.read_file("media/a.bin"), Err(FsError::NotFound)));
        drop(fs); let _ = std::fs::remove_file(path);
    }
    #[test]
    fn range_write_preserves_unmodified_bytes_and_sparse_gap_is_zero() {
        let path = temp_path("range.container"); let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "password", "test").unwrap();
        fs.write_file("file", b"abcdefghij").unwrap();
        fs.write_range("file", 3, b"XYZ").unwrap();
        assert_eq!(fs.read_file("file").unwrap(), b"abcXYZghij");
        fs.write_range("file", 13, b"!").unwrap();
        assert_eq!(fs.read_file("file").unwrap(), b"abcXYZghij\0\0\0!");
        drop(fs); let _ = std::fs::remove_file(path);
    }

    #[test]
    fn deleted_data_record_is_reused_after_reopen() {
        let path = temp_path("reuse.container");
        let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "password", "test").unwrap();
        fs.write_file("jimmy.bin", &vec![0x41; 4096]).unwrap();
        fs.delete_file("jimmy.bin").unwrap();
        let free_before = fs.reusable_space_bytes().unwrap();
        assert!(free_before >= 4096 + RECORD_HEADER_SIZE as u64 + 16);
        drop(fs);

        // Free-space state is reconstructed from the committed namespace.
        let fs = FileSystem::open(&path, "password").unwrap();
        assert_eq!(fs.reusable_space_bytes().unwrap(), free_before);
        fs.write_file("replacement.bin", &vec![0x5a; 2048]).unwrap();
        assert_eq!(fs.reusable_space_bytes().unwrap(), 0);
        assert_eq!(fs.read_file("replacement.bin").unwrap(), vec![0x5a; 2048]);
        drop(fs);

        let fs = FileSystem::open(&path, "password").unwrap();
        assert_eq!(fs.read_file("replacement.bin").unwrap(), vec![0x5a; 2048]);
        assert_eq!(fs.reusable_space_bytes().unwrap(), 0);
        drop(fs);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn wrong_password_fails_when_reading_metadata() {
        let path = temp_path("wrong-password.container"); let _ = std::fs::remove_file(&path);
        let fs = FileSystem::create(&path, "first password","test").unwrap();
        fs.write_file("secret", b"data").unwrap(); drop(fs);
        assert!(FileSystem::open(&path, "wrong password").is_err());
        let _ = std::fs::remove_file(path);
    }
}
