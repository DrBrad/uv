use rusqlite::{Connection, MAIN_DB};
use std::io::Cursor;
use crate::utils::filesystem::{FileSystem, FsError};

pub struct ContainerDatabase {
    fs: FileSystem,
    path: String,
    conn: Connection,
}

impl ContainerDatabase {
    
    pub fn open(fs: FileSystem, path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let mut conn = Connection::open_in_memory()?;

        // Keep SQLite temporary operations and rollback journals in RAM.
        conn.pragma_update(None, "temp_store", "MEMORY")?;
        conn.pragma_update(None, "journal_mode", "MEMORY")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        match fs.read_file(path) {
            Ok(data) => {
                conn.deserialize_read_exact(
                    MAIN_DB,
                    Cursor::new(&data),
                    data.len(),
                    false,
                )?;
            }
            Err(FsError::NotFound) => {
                // A new database is initialized below.
            }
            Err(e) => return Err(Box::new(e)),
        }

        // Run on both new and existing databases. The statements are idempotent,
        // so this also adds any missing tables/indexes/seeds to older containers.
        Self::initialize_schema(&conn)?;

        Ok(Self {
            fs,
            path: path.to_string(),
            conn,
        })
    }

    fn initialize_schema(conn: &Connection) -> rusqlite::Result<()> {
        conn.execute_batch(
            "
            BEGIN;

            CREATE TABLE IF NOT EXISTS settings (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                value TEXT
            );

            CREATE TABLE IF NOT EXISTS Races (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            );

            INSERT OR IGNORE INTO Races (name)
            VALUES
                ('White'),
                ('Hispanic'),
                ('Asian'),
                ('Black'),
                ('Desi'),
                ('Native American');

            CREATE TABLE IF NOT EXISTS HairColors (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            );

            INSERT OR IGNORE INTO HairColors (name)
            VALUES
                ('Brunette'),
                ('Brown'),
                ('Blonde'),
                ('Ginger'),
                ('Gray'),
                ('White'),
                ('Bald');

            CREATE TABLE IF NOT EXISTS Actors (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                age INTEGER,
                thumbnail TEXT,
                race_id INTEGER,
                hair_color_id INTEGER,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

                FOREIGN KEY (race_id) REFERENCES Races(id),
                FOREIGN KEY (hair_color_id) REFERENCES HairColors(id)
            );

            CREATE TABLE IF NOT EXISTS MediaType (
                id INTEGER PRIMARY KEY,
                extension TEXT NOT NULL UNIQUE,
                type TEXT NOT NULL
            );

            INSERT OR IGNORE INTO MediaType (extension, type)
            VALUES
                ('mp4', 'video'),
                ('mov', 'video'),
                ('avi', 'video'),
                ('mkv', 'video'),
                ('jpg', 'image'),
                ('jpeg', 'image'),
                ('png', 'image'),
                ('gif', 'image'),
                ('webp', 'image');

            CREATE TABLE IF NOT EXISTS Tags (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            );

            CREATE TABLE IF NOT EXISTS Categories (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL UNIQUE
            );

            CREATE TABLE IF NOT EXISTS Media (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                file TEXT NOT NULL,
                media_type_id INTEGER,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

                FOREIGN KEY (media_type_id) REFERENCES MediaType(id)
            );

            CREATE TABLE IF NOT EXISTS Media_Tags (
                media_id INTEGER NOT NULL,
                tag_id INTEGER NOT NULL,

                PRIMARY KEY (media_id, tag_id),

                FOREIGN KEY (media_id)
                    REFERENCES Media(id)
                    ON DELETE CASCADE,

                FOREIGN KEY (tag_id)
                    REFERENCES Tags(id)
                    ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS Media_Categories (
                media_id INTEGER NOT NULL,
                category_id INTEGER NOT NULL,

                PRIMARY KEY (media_id, category_id),

                FOREIGN KEY (media_id)
                    REFERENCES Media(id)
                    ON DELETE CASCADE,

                FOREIGN KEY (category_id)
                    REFERENCES Categories(id)
                    ON DELETE CASCADE
            );

            CREATE TABLE IF NOT EXISTS Media_Actors (
                media_id INTEGER NOT NULL,
                actor_id INTEGER NOT NULL,

                PRIMARY KEY (media_id, actor_id),

                FOREIGN KEY (media_id)
                    REFERENCES Media(id)
                    ON DELETE CASCADE,

                FOREIGN KEY (actor_id)
                    REFERENCES Actors(id)
                    ON DELETE CASCADE
            );

            CREATE TRIGGER IF NOT EXISTS update_media_timestamp
            AFTER UPDATE ON Media
            FOR EACH ROW
            WHEN NEW.updated_at = OLD.updated_at
            BEGIN
                UPDATE Media
                SET updated_at = CURRENT_TIMESTAMP
                WHERE id = NEW.id;
            END;

            COMMIT;
            ",
        )
    }

    /// Access the in-memory SQLite connection.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Serialize the in-memory database and store it inside BLAFS.
    pub fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let data = self.conn.serialize(MAIN_DB)?;
        self.fs.write_file(&self.path, &data)?;
        Ok(())
    }
}
