use rusqlite::{Connection, Result};

pub fn open_encrypted_database(
    path: &str,
    password: &str,
) -> Result<Connection> {

    let conn = Connection::open(path)?;

    // MUST be the first database configuration operation.
    // SQLCipher uses this key to encrypt/decrypt database pages.
    conn.pragma_update(None, "key", password)?;

    // Enable SQLCipher memory sanitization.
    conn.pragma_update(
        None,
        "cipher_memory_security",
        "ON",
    )?;

    // Verify that the key is correct.
    // This forces SQLCipher to read the database.
    conn.query_row(
        "SELECT count(*) FROM sqlite_master",
        [],
        |row| row.get::<_, i64>(0),
    )?;

    // Keep temporary SQLite storage in memory.
    conn.pragma_update(
        None,
        "temp_store",
        "MEMORY",
    )?;

    // Encrypt database journal handling through SQLCipher.
    // DELETE mode avoids creating a WAL and SHM pair.
    conn.pragma_update(
        None,
        "journal_mode",
        "DELETE",
    )?;

    // Reduce the chance of deleted data remaining in pages.
    conn.pragma_update(
        None,
        "secure_delete",
        "ON",
    )?;

    conn.pragma_update(
        None,
        "foreign_keys",
        "ON",
    )?;

    Ok(conn)
}

pub fn init(password: &str) -> Result<()> {

    let conn = open_encrypted_database(
        "data.db",
        password,
    )?;

    conn.execute_batch(
        "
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

            FOREIGN KEY (race_id)
                REFERENCES Races(id),

            FOREIGN KEY (hair_color_id)
                REFERENCES HairColors(id)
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

            FOREIGN KEY (media_type_id)
                REFERENCES MediaType(id)
        );

        CREATE TRIGGER IF NOT EXISTS update_media_timestamp
        AFTER UPDATE ON Media
        FOR EACH ROW
        BEGIN
            UPDATE Media
            SET updated_at = CURRENT_TIMESTAMP
            WHERE id = NEW.id;
        END;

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
        ",
    )?;

    println!("Encrypted database initialized!");

    Ok(())
}
