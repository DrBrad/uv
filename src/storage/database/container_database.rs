use crate::models::media::{Media, MediaData, MediaInput};
use crate::models::person::{Person, PersonInput};
use rusqlite::{params, params_from_iter, Connection, MAIN_DB, OptionalExtension};
use std::io::{self, Cursor, ErrorKind};
use rusqlite::types::Value;
use uv_format::FileSystem;
use crate::models::category::Category;
use crate::models::file::{File, FileInput};
use crate::models::tag::Tag;
use crate::storage::database::media_search::MediaSearch;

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

    pub async fn open(fs: FileSystem, path: &str) -> Result<Self, Box<dyn std::error::Error>> {
        // UVFS paths use forward slashes on every platform.
        let normalized = path.strip_prefix('/').unwrap_or(path);
        if normalized.is_empty() || normalized.split('/').any(|part| {
            part.is_empty() || part == "." || part == ".." || part.len() > 255
                || part.contains('\\') || part.contains('\0')
        }) {
            return Err(io::Error::new(ErrorKind::InvalidInput, "Invalid database path").into());
        }

        // Read before creating anything; propagate authentication and I/O errors.
        let data = match fs.read_file(path).await {
            Ok(data) => Some(data),
            Err(e) if e.kind() == ErrorKind::NotFound => None,
            Err(e) => return Err(e.into()),
        };

        let mut conn = Connection::open_in_memory()?;
        if let Some(data) = data {
            if data.is_empty() {
                return Err(io::Error::new(ErrorKind::InvalidData, "Empty SQLite database file").into());
            }
            conn.deserialize_read_exact(MAIN_DB, Cursor::new(&data), data.len(), false)?;
        }

        // Apply settings after deserialization as well as for new databases.
        conn.pragma_update(None, "temp_store", "MEMORY")?;
        conn.pragma_update(None, "journal_mode", "MEMORY")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        Self::initialize_schema(&conn)?;

        Ok(Self { fs, path: path.to_owned(), conn })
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
                avatar TEXT,
                notes TEXT,
                race_id INTEGER,
                hair_color_id INTEGER,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

                FOREIGN KEY (race_id) REFERENCES Races(id),
                FOREIGN KEY (hair_color_id) REFERENCES HairColors(id)
            );

            CREATE TABLE IF NOT EXISTS FileType (
                id INTEGER PRIMARY KEY,
                extension TEXT NOT NULL UNIQUE
            );

            INSERT OR IGNORE INTO FileType (id, extension)
            VALUES
                (1, 'mp4'),
                (2, 'mov'),
                (3, 'avi'),
                (4, 'mkv'),
                (5, 'jpg'),
                (6, 'jpeg'),
                (7, 'png'),
                (8, 'gif'),
                (9, 'webp');

            CREATE TABLE IF NOT EXISTS File (
                id INTEGER PRIMARY KEY,
                name TEXT NOT NULL,
                file TEXT NOT NULL UNIQUE,
                file_type_id INTEGER,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

               FOREIGN KEY (file_type_id) REFERENCES FileType(id)
            );

            CREATE TABLE IF NOT EXISTS MediaType (
                id INTEGER PRIMARY KEY,
                type TEXT NOT NULL UNIQUE
            );

            INSERT OR IGNORE INTO MediaType (id, type)
            VALUES
                (1, 'image'),
                (2, 'video'),
                (3, 'set');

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
                media_type_id INTEGER,
                created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
                updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,

                FOREIGN KEY (media_type_id) REFERENCES MediaType(id)
            );

            CREATE TABLE IF NOT EXISTS Media_Files (
                media_id INTEGER NOT NULL,
                file_id INTEGER NOT NULL,
                position INTEGER NOT NULL DEFAULT 0,

                PRIMARY KEY (media_id, file_id),
                UNIQUE (media_id, position),

                FOREIGN KEY (media_id)
                    REFERENCES Media(id)
                    ON DELETE CASCADE,

                FOREIGN KEY (file_id)
                    REFERENCES File(id)
                    ON DELETE RESTRICT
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

            CREATE INDEX IF NOT EXISTS idx_media_files_file
            ON Media_Files (file_id);

            COMMIT;
            ",
        )
    }

    /// Access the in-memory SQLite connection.
    pub fn connection(&self) -> &Connection {
        &self.conn
    }

    /// Persist the complete SQLite image in one UVFS replacement transaction.
    pub async fn save(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        if !self.conn.is_autocommit() {
            return Err(io::Error::new(ErrorKind::InvalidInput,
                                      "Commit or roll back the SQLite transaction before saving").into());
        }
        if let Some((parent, _)) = self.path.rsplit_once('/') {
            if !parent.is_empty() {
                self.fs.create_dir_all(parent).await?;
            }
        }
        let data = self.conn.serialize(MAIN_DB)?;
        self.fs.write_file(&self.path, &data).await?;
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
                avatar,
                notes,
                race_id,
                hair_color_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                person.first_name,
                person.last_name,
                person.age,
                person.avatar,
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
                avatar = ?4,
                notes = ?5,
                race_id = ?6,
                hair_color_id = ?7,
                updated_at = CURRENT_TIMESTAMP
             WHERE id = ?8",
            params![
                person.first_name,
                person.last_name,
                person.age,
                person.avatar,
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





    pub fn get_file(
        &self,
        id: i64,
    ) -> rusqlite::Result<Option<File>> {
        use rusqlite::OptionalExtension;

        self.conn.query_row(
            "SELECT * FROM File WHERE id = ?1",
            params![id],
            File::from_row,
        ).optional()
    }

    pub fn file_exists(
        &self,
        hash: &str,
    ) -> rusqlite::Result<bool> {
        self.conn.query_row(
            "SELECT EXISTS (
            SELECT 1
            FROM File
            WHERE file = ?1
        )",
            params![hash],
            |row| row.get(0),
        )
    }

    pub fn add_file(
        &self,
        file: &FileInput,
    ) -> rusqlite::Result<i64> {
        self.conn.execute(
            "INSERT INTO File (
            name,
            file,
            file_type_id
         ) VALUES (?1, ?2, ?3)
         ON CONFLICT(file) DO NOTHING",
            params![
            file.name,
            file.file,
            file.file_type_id,
        ],
        )?;

        self.conn.query_row(
            "SELECT id FROM File WHERE file = ?1",
            params![file.file],
            |row| row.get(0),
        )
    }

    pub fn delete_file(
        &self,
        id: i64,
    ) -> rusqlite::Result<bool> {
        let changed = self.conn.execute(
            "DELETE FROM File WHERE id = ?1",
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
            |row| Media::from_row(row, &self.conn),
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
        self.conn.query_row(
            "SELECT * FROM Media WHERE id = ?1",
            params![id],
            |row| Media::from_row(row, &self.conn),
        ).optional()
    }

    pub fn get_all_media_data(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Option<MediaData>> {
        let Some(media) = self.get_media(media_id)? else {
            return Ok(None);
        };

        Ok(Some(MediaData {
            media,
            people: self.get_media_people(media_id)?,
            tags: self.get_media_tags(media_id)?,
            categories: self.get_media_categories(media_id)?,
            files: self.get_media_files(media_id)?,
        }))
    }

    pub fn search_media(
        &self,
        search: &str,
        page: u32,
        page_size: u32,
    ) -> rusqlite::Result<Page<Media>> {
        let search = MediaSearch::parse(search);

        self.search_media_filtered(&search, page, page_size)
    }

    pub fn search_media_filtered(
        &self,
        search: &MediaSearch,
        page: u32,
        page_size: u32,
    ) -> rusqlite::Result<Page<Media>> {
        let page_size = page_size.clamp(1, 500);
        let offset = i64::from(page) * i64::from(page_size);

        let mut conditions = Vec::<String>::new();
        let mut values = Vec::<Value>::new();

        // Search title.
        if !search.title.is_empty() {
            conditions.push(
                "m.title LIKE ? ESCAPE '\\'".to_string()
            );

            let title = search.title
                .replace('\\', "\\\\")
                .replace('%', "\\%")
                .replace('_', "\\_");

            values.push(Value::Text(format!("%{}%", title)));
        }

        // Require every specified tag.
        for tag in &search.tags {
            conditions.push(
                "EXISTS (
                SELECT 1
                FROM Media_Tags mt
                INNER JOIN Tags t
                    ON t.id = mt.tag_id
                WHERE mt.media_id = m.id
                  AND t.name = ? COLLATE NOCASE
            )".to_string()
            );

            values.push(Value::Text(tag.clone()));
        }

        // Require every specified category.
        for category in &search.categories {
            conditions.push(
                "EXISTS (
                SELECT 1
                FROM Media_Categories mc
                INNER JOIN Categories c
                    ON c.id = mc.category_id
                WHERE mc.media_id = m.id
                  AND c.name = ? COLLATE NOCASE
            )".to_string()
            );

            values.push(Value::Text(category.clone()));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", conditions.join(" AND "))
        };

        // Count matching media.
        let count_sql = format!(
            "SELECT COUNT(*) FROM Media m{}",
            where_clause
        );

        let total_items = self.conn.query_row(
            &count_sql,
            params_from_iter(values.iter()),
            |row| row.get::<_, i64>(0),
        )? as u64;

        let total_pages = total_items.div_ceil(
            u64::from(page_size)
        );

        // Retrieve the requested page.
        let sql = format!(
            "SELECT m.*
         FROM Media m{}
         ORDER BY m.updated_at DESC, m.id DESC
         LIMIT ? OFFSET ?",
            where_clause
        );

        values.push(Value::Integer(i64::from(page_size)));
        values.push(Value::Integer(offset));

        let mut stmt = self.conn.prepare_cached(&sql)?;

        let items = stmt.query_map(
            params_from_iter(values.iter()),
            |row| Media::from_row(row, &self.conn),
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

    pub fn get_media_file_ids(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Vec<i64>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT file_id
         FROM Media_Files
         WHERE media_id = ?1
         ORDER BY position ASC"
        )?;

        let rows = stmt.query_map(
            params![media_id],
            |row| row.get::<_, i64>(0),
        )?;

        rows.collect()
    }

    pub fn get_media_files(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Vec<File>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT f.*
         FROM File f
         INNER JOIN Media_Files mf
             ON mf.file_id = f.id
         WHERE mf.media_id = ?1
         ORDER BY mf.position ASC"
        )?;

        let rows = stmt.query_map(
            params![media_id],
            File::from_row,
        )?;

        rows.collect()
    }

    pub fn add_media(
        &self,
        media: &MediaInput,
    ) -> rusqlite::Result<i64> {
        let tx = self.conn.unchecked_transaction()?;

        tx.execute(
            "INSERT INTO Media (
            title,
            media_type_id
         ) VALUES (?1, ?2)",
            params![
            media.title,
            media.media_type_id,
        ],
        )?;

        let media_id = tx.last_insert_rowid();

        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO Media_Files (
                media_id,
                file_id,
                position
             ) VALUES (?1, ?2, ?3)"
            )?;

            for (position, file_id) in media.file_id.iter().enumerate() {
                stmt.execute(params![
                media_id,
                file_id,
                position as i64,
            ])?;
            }
        }

        tx.commit()?;

        Ok(media_id)
    }

    pub fn update_media(
        &self,
        id: i64,
        media: &MediaInput,
    ) -> rusqlite::Result<bool> {
        let tx = self.conn.unchecked_transaction()?;

        let changed = tx.execute(
            "UPDATE Media SET
            title = ?1,
            media_type_id = ?2,
            updated_at = CURRENT_TIMESTAMP
         WHERE id = ?3",
            params![
            media.title,
            media.media_type_id,
            id,
        ],
        )?;

        if changed == 0 {
            return Ok(false);
        }

        tx.execute(
            "DELETE FROM Media_Files WHERE media_id = ?1",
            params![id],
        )?;

        {
            let mut stmt = tx.prepare_cached(
                "INSERT INTO Media_Files (
                media_id,
                file_id,
                position
             ) VALUES (?1, ?2, ?3)"
            )?;

            for (position, file_id) in media.file_id.iter().enumerate() {
                stmt.execute(params![
                id,
                file_id,
                position as i64,
            ])?;
            }
        }

        tx.commit()?;

        Ok(true)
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
            |row| Media::from_row(row, &self.conn),
        )?;

        rows.collect()
    }

    pub fn get_media_tags(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Vec<Tag>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT t.*
         FROM Tags t
         INNER JOIN Media_Tags mt
             ON t.id = mt.tag_id
         WHERE mt.media_id = ?1
         ORDER BY t.name COLLATE NOCASE"
        )?;

        let rows = stmt.query_map(
            params![media_id],
            Tag::from_row,
        )?;

        rows.collect()
    }

    pub fn search_tags(
        &self,
        search: &str,
        limit: u32,
    ) -> rusqlite::Result<Vec<Tag>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT *
         FROM Tags
         WHERE name LIKE ?1
         ORDER BY
             CASE
                 WHEN name = ?2 COLLATE NOCASE THEN 0
                 WHEN name LIKE ?3 COLLATE NOCASE THEN 1
                 ELSE 2
             END,
             name COLLATE NOCASE
         LIMIT ?4"
        )?;

        let search_start = format!("{}%", search);
        let search_contains = format!("%{}%", search);

        let rows = stmt.query_map(
            params![
            search_contains,
            search,
            search_start,
            limit
        ],
            Tag::from_row,
        )?;

        rows.collect()
    }

    pub fn add_tag(
        &self,
        name: &str,
    ) -> rusqlite::Result<i64> {
        let name = name.trim();

        if name.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Empty tag name".to_string()
            ));
        }

        self.conn.execute(
            "INSERT INTO Tags (name)
         SELECT ?1
         WHERE NOT EXISTS (
             SELECT 1 FROM Tags
             WHERE name = ?1 COLLATE NOCASE
         )",
            params![name],
        )?;

        self.conn.query_row(
            "SELECT id FROM Tags
         WHERE name = ?1 COLLATE NOCASE
         ORDER BY id LIMIT 1",
            params![name],
            |row| row.get(0),
        )
    }

    pub fn get_media_categories(
        &self,
        media_id: i64,
    ) -> rusqlite::Result<Vec<Category>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT c.*
         FROM Categories c
         INNER JOIN Media_Categories mc
             ON c.id = mc.category_id
         WHERE mc.media_id = ?1
         ORDER BY c.name COLLATE NOCASE"
        )?;

        let rows = stmt.query_map(
            params![media_id],
            Category::from_row,
        )?;

        rows.collect()
    }

    pub fn search_categories(
        &self,
        search: &str,
        limit: u32,
    ) -> rusqlite::Result<Vec<Category>> {
        let mut stmt = self.conn.prepare_cached(
            "SELECT *
         FROM Categories
         WHERE name LIKE ?1
         ORDER BY
             CASE
                 WHEN name = ?2 COLLATE NOCASE THEN 0
                 WHEN name LIKE ?3 COLLATE NOCASE THEN 1
                 ELSE 2
             END,
             name COLLATE NOCASE
         LIMIT ?4"
        )?;

        let search_start = format!("{}%", search);
        let search_contains = format!("%{}%", search);

        let rows = stmt.query_map(
            params![
            search_contains,
            search,
            search_start,
            limit
        ],
            Category::from_row,
        )?;

        rows.collect()
    }

    pub fn add_category(
        &self,
        name: &str,
    ) -> rusqlite::Result<i64> {
        let name = name.trim();

        if name.is_empty() {
            return Err(rusqlite::Error::InvalidParameterName(
                "Empty category name".to_string()
            ));
        }

        self.conn.execute(
            "INSERT INTO Categories (name)
         SELECT ?1
         WHERE NOT EXISTS (
             SELECT 1 FROM Categories
             WHERE name = ?1 COLLATE NOCASE
         )",
            params![name],
        )?;

        self.conn.query_row(
            "SELECT id FROM Categories
         WHERE name = ?1 COLLATE NOCASE
         ORDER BY id LIMIT 1",
            params![name],
            |row| row.get(0),
        )
    }
}
