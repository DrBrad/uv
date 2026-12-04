use crate::models::media::{Media, MediaInput};
use crate::models::person::{Person, PersonInput};
use crate::storage::filesystem::{FileSystem, FsError};
use rusqlite::{Connection, MAIN_DB, params};
use std::io::Cursor;

#[derive(Debug, Clone)]
pub struct Page<T> {
    pub items: Vec<T>,
    pub page: u32,
    pub page_size: u32,
    pub total_items: u64,
    pub total_pages: u64,
    pub has_next: bool,
    pub has_previous: bool,
}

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
                ('Red'),
                ('Gray'),
                ('White'),
                ('Bald'),
                ('Other');

            CREATE TABLE IF NOT EXISTS People (
                id INTEGER PRIMARY KEY,
                first_name TEXT NOT NULL,
                last_name TEXT,
                age INTEGER,
                thumbnail TEXT,
                notes TEXT,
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

            CREATE TABLE IF NOT EXISTS Media_People (
                media_id INTEGER NOT NULL,
                people_id INTEGER NOT NULL,

                PRIMARY KEY (media_id, people_id),

                FOREIGN KEY (media_id)
                    REFERENCES Media(id)
                    ON DELETE CASCADE,

                FOREIGN KEY (people_id)
                    REFERENCES People(id)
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



            CREATE INDEX IF NOT EXISTS idx_media_updated
            ON Media (updated_at DESC, id DESC);

            CREATE INDEX IF NOT EXISTS idx_media_type
            ON Media (media_type_id);

            CREATE INDEX IF NOT EXISTS idx_people_name
            ON People (first_name COLLATE NOCASE,
                       last_name COLLATE NOCASE);

            CREATE INDEX IF NOT EXISTS idx_media_people_person
            ON Media_People (people_id);

            CREATE INDEX IF NOT EXISTS idx_media_tags_tag
            ON Media_Tags (tag_id);

            CREATE INDEX IF NOT EXISTS idx_media_categories_category
            ON Media_Categories (category_id);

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





    pub fn get_random_people(
        &self,
        limit: u32,
    ) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT *
             FROM People
             ORDER BY RANDOM()
             LIMIT ?1"
        )?;

        let rows = stmt.query_map(
            params![limit],
            Person::from_row,
        )?;

        rows.collect()
    }

    pub fn get_person(
        &self,
        id: i64,
    ) -> rusqlite::Result<Option<Person>> {
        use rusqlite::OptionalExtension;

        self.conn.query_row(
            "SELECT * FROM People WHERE id = ?1",
            params![id],
            Person::from_row,
        ).optional()
    }

    pub fn get_all_people(
        &self,
    ) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT *
             FROM People
             ORDER BY first_name COLLATE NOCASE,
                      last_name COLLATE NOCASE,
                      id"
        )?;

        let rows = stmt.query_map([], Person::from_row)?;

        rows.collect()
    }

    pub fn search_people(
        &self,
        search: &str,
        limit: u32,
    ) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT *
             FROM People
             WHERE first_name LIKE ?1
                OR last_name LIKE ?1
                OR (first_name || ' ' ||
                    COALESCE(last_name, '')) LIKE ?1
             ORDER BY first_name COLLATE NOCASE
             LIMIT ?2"
        )?;

        let rows = stmt.query_map(
            params![format!("%{}%", search), limit],
            Person::from_row,
        )?;

        rows.collect()
    }

    pub fn add_person(
        &self,
        person: &PersonInput,
    ) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO People (
                first_name,
                last_name,
                age,
                thumbnail,
                notes,
                race_id,
                hair_color_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                person.first_name,
                person.last_name,
                person.age,
                person.thumbnail,
                person.notes,
                person.race_id,
                person.hair_color_id,
            ],
        )?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_person(
        &self,
        id: i64,
        person: &PersonInput,
    ) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "UPDATE People SET
                first_name = ?1,
                last_name = ?2,
                age = ?3,
                thumbnail = ?4,
                notes = ?5,
                race_id = ?6,
                hair_color_id = ?7,
                updated_at = CURRENT_TIMESTAMP
             WHERE id = ?8",
            params![
                person.first_name,
                person.last_name,
                person.age,
                person.thumbnail,
                person.notes,
                person.race_id,
                person.hair_color_id,
                id,
            ],
        )?;

        Ok(changed > 0)
    }

    pub fn delete_person(
        &self,
        id: i64,
    ) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "DELETE FROM People WHERE id = ?1",
            params![id],
        )?;

        Ok(changed > 0)
    }








    pub fn get_media_page(
        &self,
        page: u32,
        page_size: u32,
    ) -> rusqlite::Result<Page<Media>> {
        let page_size = page_size.clamp(1, 500);
        let offset = i64::from(page) * i64::from(page_size);

        let total_items: u64 = self.conn.query_row(
            "SELECT COUNT(*) FROM Media",
            [],
            |row| row.get::<_, i64>(0),
        )? as u64;

        let total_pages = total_items.div_ceil(
            u64::from(page_size)
        );

        let mut stmt = self.conn.prepare_cached(
            "SELECT *
             FROM Media
             ORDER BY updated_at DESC, id DESC
             LIMIT ?1 OFFSET ?2"
        )?;

        let items = stmt.query_map(
            params![page_size, offset],
            Media::from_row,
        )?.collect::<rusqlite::Result<Vec<_>>>()?;

        Ok(Page {
            items,
            page,
            page_size,
            total_items,
            total_pages,
            has_next: u64::from(page) + 1 < total_pages,
            has_previous: page > 0,
        })
    }

    pub fn get_media(
        &self,
        id: i64,
    ) -> rusqlite::Result<Option<Media>> {
        use rusqlite::OptionalExtension;

        self.conn.query_row(
            "SELECT * FROM Media WHERE id = ?1",
            params![id],
            Media::from_row,
        ).optional()
    }

    pub fn add_media(
        &self,
        media: &MediaInput,
    ) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO Media (
                title,
                file,
                media_type_id
             ) VALUES (?1, ?2, ?3)",
            params![
                media.title,
                media.file,
                media.media_type_id,
            ],
        )?;

        Ok(self.conn.last_insert_rowid())
    }

    pub fn update_media(
        &self,
        id: i64,
        media: &MediaInput,
    ) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "UPDATE Media SET
                title = ?1,
                file = ?2,
                media_type_id = ?3,
                updated_at = CURRENT_TIMESTAMP
             WHERE id = ?4",
            params![
                media.title,
                media.file,
                media.media_type_id,
                id,
            ],
        )?;

        Ok(changed > 0)
    }

    pub fn delete_media(
        &self,
        id: i64,
    ) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "DELETE FROM Media WHERE id = ?1",
            params![id],
        )?;

        Ok(changed > 0)
    }


    pub fn add_media_person(
        &self,
        media_id: i64,
        person_id: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO Media_People (
                media_id, people_id
             ) VALUES (?1, ?2)",
            params![media_id, person_id],
        )?;

        Ok(())
    }

    pub fn add_media_tag(
        &self,
        media_id: i64,
        tag_id: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO Media_Tags (
                media_id, tag_id
             ) VALUES (?1, ?2)",
            params![media_id, tag_id],
        )?;

        Ok(())
    }

    pub fn add_media_category(
        &self,
        media_id: i64,
        category_id: i64,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO Media_Categories (
                media_id, category_id
             ) VALUES (?1, ?2)",
            params![media_id, category_id],
        )?;

        Ok(())
    }

    pub fn get_media_people(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Vec<Person>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT People.*
             FROM People
             INNER JOIN Media_People
                ON People.id = Media_People.people_id
             WHERE Media_People.media_id = ?1"
        )?;

        let rows = stmt.query_map(
            params![media_id],
            Person::from_row,
        )?;

        rows.collect()
    }

    pub fn get_person_media(
        &self,
        person_id: i64,
    ) -> rusqlite::Result<Vec<Media>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT Media.*
             FROM Media
             INNER JOIN Media_People
                ON Media.id = Media_People.media_id
             WHERE Media_People.people_id = ?1
             ORDER BY Media.updated_at DESC, Media.id DESC"
        )?;

        let rows = stmt.query_map(
            params![person_id],
            Media::from_row,
        )?;

        rows.collect()
    }
}
