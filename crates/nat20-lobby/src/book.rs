//! The lobby's book: the accounts, their heroes and stories and the tables that run, in one SQLite
//! file on the lobby's volume (decision 0141). One process writes it.
//!
//! No token is in it: an account's is kept as its hash, and a story's links go with their table.
//! A link of a table that runs is, so a second device is given the same one; it opens that table
//! only and is gone when the table is.

use std::{
    path::Path,
    sync::{Mutex, MutexGuard},
};

use nat20_seat_contract::{GameHero, GameLeft, HeroFiles, Language, OwnHero, StoryInfo};
use rusqlite::{Connection, OptionalExtension, Row, Transaction, params};
use sha2::{Digest, Sha256};

use crate::sign_in::SignedIn;

/// How long a nonce is good for, in seconds: time to type a password and find the code of a second
/// factor.
pub const NONCE_LIFE: u32 = 15 * 60;

/// Devices that stay signed up to one account; the oldest gives way.
const DEVICES: u32 = 8;

/// The book as it first was. A table that is new since stands here too; a change to one that was
/// here goes into [`CHANGES`].
const TABLES: &str = "
CREATE TABLE IF NOT EXISTS nonces (
    nonce   TEXT PRIMARY KEY,
    expires INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS accounts (
    id            TEXT PRIMARY KEY,
    subject       TEXT UNIQUE,
    email         TEXT,
    name          TEXT,
    created       INTEGER NOT NULL,
    last_seen     INTEGER NOT NULL,
    tables_opened INTEGER NOT NULL DEFAULT 0,
    deleting      INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS tokens (
    hash    TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    issued  INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS stories (
    id          TEXT PRIMARY KEY,
    account     TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    request     TEXT NOT NULL,
    adventure   TEXT NOT NULL,
    own_hero    TEXT,
    title       TEXT NOT NULL,
    hero        TEXT NOT NULL,
    language    TEXT NOT NULL,
    place       TEXT,
    last_played INTEGER NOT NULL,
    last_table  TEXT,
    ended       INTEGER NOT NULL DEFAULT 0,
    deleting    INTEGER NOT NULL DEFAULT 0,
    UNIQUE (account, request)
) STRICT;
CREATE TABLE IF NOT EXISTS heroes (
    id      TEXT PRIMARY KEY,
    account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    made_at TEXT NOT NULL UNIQUE,
    hero    TEXT NOT NULL,
    dead    INTEGER NOT NULL DEFAULT 0
) STRICT;
CREATE TABLE IF NOT EXISTS spent_requests (
    account TEXT NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    request TEXT NOT NULL,
    PRIMARY KEY (account, request)
) STRICT;
CREATE TABLE IF NOT EXISTS tables (
    account TEXT PRIMARY KEY REFERENCES accounts (id),
    id      TEXT NOT NULL UNIQUE,
    story   TEXT REFERENCES stories (id),
    link    TEXT,
    opened  INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS builds (
    id    INTEGER PRIMARY KEY AUTOINCREMENT,
    wires TEXT NOT NULL,
    image TEXT NOT NULL,
    turn  INTEGER NOT NULL,
    UNIQUE (wires, image)
) STRICT;
CREATE TABLE IF NOT EXISTS apps (
    wires TEXT PRIMARY KEY,
    asked INTEGER NOT NULL,
    kept  TEXT
) STRICT;
";

/// What changed in the book's tables since, in order. SQLite's `user_version` says how many of them
/// a book has.
const CHANGES: &[&str] = &[
    "ALTER TABLE stories ADD COLUMN openings INTEGER NOT NULL DEFAULT 0",
    "ALTER TABLE stories ADD COLUMN build INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE tables ADD COLUMN build INTEGER NOT NULL DEFAULT 0",
];

fn bring_up(book: &Connection) -> rusqlite::Result<()> {
    book.execute_batch(TABLES)?;
    let has: u32 = book.pragma_query_value(None, "user_version", |row| row.get(0))?;
    for (now, change) in (1..).zip(CHANGES).skip(has as usize) {
        book.execute_batch(&format!(
            "BEGIN; {change}; PRAGMA user_version = {now}; COMMIT;"
        ))?;
    }
    Ok(())
}

/// The book. Every call is one short transaction.
pub struct Book(Mutex<Connection>);

/// An account as `nat20 accounts` lists it for Stas.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    /// Our id, which its records lie under.
    pub id: String,
    /// The address the sign-in told, if any.
    pub email: Option<String>,
    /// The name the sign-in told, if any.
    pub name: Option<String>,
    /// When it was made, in seconds since 1970.
    pub created: i64,
    /// When it last asked for anything.
    pub last_seen: i64,
    /// How many tables were opened for it.
    pub tables_opened: u32,
    /// Whether it is being deleted.
    pub deleting: bool,
}

/// A story to begin.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NewStory {
    /// The app's id for the request.
    pub request: String,
    /// The adventure's folder.
    pub adventure: String,
    /// The player's own hero, by id.
    pub own_hero: Option<String>,
    /// The adventure's title, in `language`.
    pub title: String,
    /// The hero's name, in `language`.
    pub hero: String,
    /// The language it is told in.
    pub language: Language,
}

/// A made hero as the lobby keeps them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hero {
    /// What the account knows them by.
    pub id: String,
    /// The hero, as the last table left them.
    pub hero: GameHero,
    /// The story they are in, while it has not ended.
    pub story: Option<String>,
}

impl Hero {
    /// The hero as the player's list has them.
    pub fn listed(self) -> OwnHero {
        let Hero { id, hero, story } = self;
        OwnHero {
            id,
            name: hero.name,
            species: hero.species,
            trade: hero.trade,
            level: hero.level,
            doodle: hero.doodle,
            travelled: hero.travelled,
            story,
        }
    }
}

/// A story as the lobby opens it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Story {
    /// Its id.
    pub id: String,
    /// The adventure's folder.
    pub adventure: String,
    /// The player's own hero, by id.
    pub own_hero: Option<String>,
    /// The language it is told in.
    pub language: Language,
    /// A table of it has opened: one that never did is on no list, and holds no hero.
    pub opened: bool,
    /// The build that may have saved it last ([`crate::builds::Build::id`]); 0 before any.
    pub build: i64,
}

/// One opening of a story: the account has one table at a time, so nobody else writes as it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opening {
    /// Whose story it is.
    pub account: String,
    /// The story.
    pub story: String,
    /// Which opening it is, from 1.
    pub number: u32,
}

/// A table that runs, or that was about to when the lobby went down.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Table {
    /// Its id.
    pub id: String,
    /// Whose it is.
    pub account: String,
    /// The story it plays; `None` for a visit to the arrivals book.
    pub story: Option<String>,
    /// Its link, once it is ready.
    pub link: Option<String>,
    /// The build it runs ([`crate::builds::Build::id`]).
    pub build: i64,
}

/// Whether a table may start.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Claim {
    /// It may: its row is there.
    Yours,
    /// As many run as may.
    Full,
    /// The account or the story is being deleted, or the account has a table already.
    Refused,
}

pub(crate) type Said<T> = Result<T, String>;

pub(crate) fn told(error: rusqlite::Error) -> String {
    format!("the lobby's book: {error}")
}

/// What an account token is kept as.
fn written(hero: &GameHero) -> Said<String> {
    serde_json::to_string(hero).map_err(|e| e.to_string())
}

fn hash(token: &str) -> String {
    data_encoding::HEXLOWER.encode(&Sha256::digest(token.as_bytes()))
}

fn word(language: Language) -> &'static str {
    match language {
        Language::En => "en",
        Language::Ru => "ru",
    }
}

fn language(word: &str) -> Language {
    if word == "ru" {
        Language::Ru
    } else {
        Language::En
    }
}

impl Book {
    /// The book in `file`, made with its folder, for this user only, when it is not there.
    pub fn open(file: &Path) -> Said<Self> {
        if !file.exists() {
            nat20_table::home::write_private(file, b"")
                .map_err(|e| format!("{}: {e}", file.display()))?;
        }
        let book = Connection::open(file).map_err(told)?;
        book.pragma_update(None, "journal_mode", "WAL")
            .and_then(|()| book.pragma_update(None, "synchronous", "FULL"))
            .and_then(|()| book.pragma_update(None, "foreign_keys", true))
            // What is deleted is written over, not only let go.
            .and_then(|()| book.pragma_update(None, "secure_delete", true))
            .and_then(|()| bring_up(&book))
            .map_err(told)?;
        Ok(Self(Mutex::new(book)))
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Connection> {
        self.0.lock().expect("book lock")
    }

    pub(crate) fn change<T>(
        &self,
        how: impl FnOnce(&Transaction) -> rusqlite::Result<T>,
    ) -> Said<T> {
        let mut book = self.lock();
        let change = book.transaction().map_err(told)?;
        let done = how(&change).map_err(told)?;
        change.commit().map_err(told)?;
        Ok(done)
    }

    /// Writes down a nonce made `now`; those that are over go.
    pub fn keep_nonce(&self, nonce: &str, now: i64) -> Said<()> {
        self.change(|book| {
            book.execute("DELETE FROM nonces WHERE expires <= ?1", [now])?;
            let expires = now + i64::from(NONCE_LIFE);
            book.execute(
                "INSERT INTO nonces VALUES (?1, ?2)",
                params![nonce, expires],
            )?;
            Ok(())
        })
    }

    /// Spends the nonce of `who` and gives their account a new `token`, the account made the first
    /// time. False when the nonce is none of ours, is over or was spent before.
    pub fn sign_up(&self, who: &SignedIn, token: &str, now: i64) -> Said<bool> {
        self.change(|book| {
            let spent = book.execute(
                "DELETE FROM nonces WHERE nonce = ?1 AND expires > ?2",
                params![who.nonce, now],
            )?;
            if spent == 0 {
                return Ok(false);
            }
            let account: String = book.query_row(
                "INSERT INTO accounts (id, subject, email, name, created, last_seen)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?5)
                 ON CONFLICT (subject) DO UPDATE
                 SET email = excluded.email, name = excluded.name, last_seen = excluded.last_seen
                 RETURNING id",
                params![
                    nat20_table::token::fresh(),
                    who.subject,
                    who.email,
                    who.name,
                    now
                ],
                |row| row.get(0),
            )?;
            book.execute(
                "INSERT INTO tokens VALUES (?1, ?2, ?3)",
                params![hash(token), account, now],
            )?;
            book.execute(
                "DELETE FROM tokens WHERE account = ?1 AND hash NOT IN (
                     SELECT hash FROM tokens WHERE account = ?1
                     ORDER BY issued DESC, rowid DESC LIMIT ?2)",
                params![account, DEVICES],
            )?;
            Ok(true)
        })
    }

    /// The account `token` opens, seen `now`.
    pub fn account(&self, token: &str, now: i64) -> Said<Option<String>> {
        self.change(|book| {
            book.query_row(
                "UPDATE accounts SET last_seen = ?2 WHERE deleting = 0
                 AND id = (SELECT account FROM tokens WHERE hash = ?1) RETURNING id",
                params![hash(token), now],
                |row| row.get(0),
            )
            .optional()
        })
    }

    /// Every account, the newest first.
    pub fn accounts(&self) -> Said<Vec<Account>> {
        let sql = "SELECT id, email, name, created, last_seen, tables_opened, deleting
                   FROM accounts ORDER BY created DESC, id";
        self.list(sql, [], |row| {
            Ok(Account {
                id: row.get(0)?,
                email: row.get(1)?,
                name: row.get(2)?,
                created: row.get(3)?,
                last_seen: row.get(4)?,
                tables_opened: row.get(5)?,
                deleting: row.get(6)?,
            })
        })
    }

    pub(crate) fn list<T>(
        &self,
        sql: &str,
        with: impl rusqlite::Params,
        read: impl FnMut(&Row) -> rusqlite::Result<T>,
    ) -> Said<Vec<T>> {
        let book = self.lock();
        let mut asked = book.prepare(sql).map_err(told)?;
        let rows = asked.query_map(with, read).map_err(told)?;
        rows.collect::<Result<_, _>>().map_err(told)
    }

    /// The account's list: its stories that were opened once and have not ended, the last played
    /// first.
    pub fn stories(&self, account: &str) -> Said<Vec<StoryInfo>> {
        let sql = "SELECT id, title, hero, place, language, last_played FROM stories
                   WHERE account = ?1 AND last_table IS NOT NULL AND ended = 0 AND deleting = 0
                   ORDER BY last_played DESC, rowid DESC";
        self.list(sql, [account], |row| {
            let played: i64 = row.get(5)?;
            Ok(StoryInfo {
                id: row.get(0)?,
                title: row.get(1)?,
                hero: row.get(2)?,
                place: row.get(3)?,
                language: language(&row.get::<_, String>(4)?),
                last_played: jiff::Timestamp::from_second(played)
                    .unwrap_or_default()
                    .to_string(),
            })
        })
    }

    /// The story `id` of `account`, when it can still be played.
    pub fn story(&self, account: &str, id: &str) -> Said<Option<Story>> {
        self.find_story("id", account, id)
    }

    /// The story `account` began with `request`, when it can still be played.
    pub fn story_asked_as(&self, account: &str, request: &str) -> Said<Option<Story>> {
        self.find_story("request", account, request)
    }

    fn find_story(&self, by: &'static str, account: &str, value: &str) -> Said<Option<Story>> {
        let sql = format!(
            "SELECT id, adventure, own_hero, language, last_table IS NOT NULL, build FROM stories
             WHERE account = ?1 AND {by} = ?2 AND ended = 0 AND deleting = 0"
        );
        let read = |row: &Row| {
            Ok(Story {
                id: row.get(0)?,
                adventure: row.get(1)?,
                own_hero: row.get(2)?,
                language: language(&row.get::<_, String>(3)?),
                opened: row.get(4)?,
                build: row.get(5)?,
            })
        };
        let book = self.lock();
        book.query_row(&sql, [account, value], read)
            .optional()
            .map_err(told)
    }

    /// The living heroes of `account`, the newest first.
    pub fn heroes(&self, account: &str) -> Said<Vec<Hero>> {
        // A story that never opened is on no list, and holds nobody.
        let sql = "SELECT heroes.id, heroes.hero, (
                       SELECT stories.id FROM stories WHERE own_hero = heroes.id
                       AND last_table IS NOT NULL AND ended = 0 AND deleting = 0)
                   FROM heroes WHERE account = ?1 AND dead = 0 ORDER BY rowid DESC";
        let rows = self.list(sql, [account], |row| {
            Ok((row.get(0)?, row.get::<_, String>(1)?, row.get(2)?))
        })?;
        let read = |(id, hero, story): (_, String, _)| {
            let hero = serde_json::from_str(&hero).map_err(|e| format!("a hero: {e}"))?;
            Ok(Hero { id, hero, story })
        };
        rows.into_iter().map(read).collect()
    }

    /// Writes down the hero the arrivals book of `table` made. A story's hero comes with its end
    /// ([`Book::left`]).
    pub fn keep_hero(&self, table: &str, hero: &GameHero) -> Said<()> {
        let kept = written(hero)?;
        self.change(|book| {
            book.execute(
                "INSERT INTO heroes (id, account, made_at, hero, dead)
                 SELECT ?2, account, id, ?3, ?4 FROM tables WHERE id = ?1 AND story IS NULL
                 ON CONFLICT (made_at) DO UPDATE SET hero = excluded.hero, dead = excluded.dead",
                params![table, nat20_table::token::fresh(), kept, hero.dead],
            )
        })
        .map(|_| ())
    }

    /// The player's own hero of the story `table` plays, when it has one.
    pub fn hero_at(&self, table: &str) -> Said<Option<HeroFiles>> {
        let sql = "SELECT heroes.hero FROM tables JOIN stories ON stories.id = tables.story
                   JOIN heroes ON heroes.id = stories.own_hero WHERE tables.id = ?1";
        let kept: Option<String> = self.list(sql, [table], |row| row.get(0))?.pop();
        let read = |kept: String| serde_json::from_str::<GameHero>(&kept).map(|hero| hero.files);
        kept.map(read)
            .transpose()
            .map_err(|e| format!("a hero: {e}"))
    }

    /// Writes down a story to begin. Asked again with its request, it is the same story, and none
    /// once that story is over or deleted.
    pub fn begin(&self, account: &str, new: &NewStory, now: i64) -> Said<Option<Story>> {
        self.change(|book| {
            book.execute(
                "INSERT INTO stories
                     (id, account, request, adventure, own_hero, title, hero, language, last_played)
                 SELECT ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9
                 WHERE NOT EXISTS
                     (SELECT 1 FROM spent_requests WHERE account = ?2 AND request = ?3)
                 ON CONFLICT (account, request) DO NOTHING",
                params![
                    nat20_table::token::fresh(),
                    account,
                    new.request,
                    new.adventure,
                    new.own_hero,
                    new.title,
                    new.hero,
                    word(new.language),
                    now
                ],
            )
        })?;
        self.story_asked_as(account, &new.request)
    }

    /// The table that runs for `account`.
    pub fn table(&self, account: &str) -> Said<Option<Table>> {
        let sql = "SELECT id, account, story, link, build FROM tables WHERE account = ?1";
        Ok(self.list(sql, [account], table_of)?.pop())
    }

    /// Every table that runs.
    pub fn tables(&self) -> Said<Vec<Table>> {
        let sql = "SELECT id, account, story, link, build FROM tables ORDER BY opened, id";
        self.list(sql, [], table_of)
    }

    /// Writes `table` down before it starts, when fewer than `most` run and its account may have
    /// one.
    pub fn claim(&self, table: &Table, most: u32, now: i64) -> Said<Claim> {
        self.change(|book| {
            let may: bool = book.query_row(
                "SELECT EXISTS (SELECT 1 FROM accounts WHERE id = ?1 AND deleting = 0)
                    AND NOT EXISTS (SELECT 1 FROM tables WHERE account = ?1)
                    AND (?2 IS NULL OR EXISTS
                        (SELECT 1 FROM stories WHERE id = ?2 AND account = ?1
                         AND ended = 0 AND deleting = 0))",
                params![table.account, table.story],
                |row| row.get(0),
            )?;
            if !may {
                return Ok(Claim::Refused);
            }
            let put = book.execute(
                "INSERT INTO tables (account, id, story, opened, build)
                 SELECT ?1, ?2, ?3, ?4, ?6 WHERE (SELECT count(*) FROM tables) < ?5",
                params![table.account, table.id, table.story, now, most, table.build],
            )?;
            if put == 0 {
                return Ok(Claim::Full);
            }
            // A number of its own each time, whatever becomes of the table: what it writes lies
            // apart from every other opening's.
            book.execute(
                "UPDATE stories SET openings = openings + 1 WHERE id = ?1",
                [&table.story],
            )?;
            Ok(Claim::Yours)
        })
    }

    /// Which opening of which story `table` is; `None` for a table that is not in the book any
    /// more, or plays no story.
    pub fn opening(&self, table: &str) -> Said<Option<Opening>> {
        let sql = "SELECT stories.account, stories.id, stories.openings
                   FROM tables JOIN stories ON stories.id = tables.story WHERE tables.id = ?1";
        let read = |row: &Row| {
            Ok(Opening {
                account: row.get(0)?,
                story: row.get(1)?,
                number: row.get(2)?,
            })
        };
        let book = self.lock();
        book.query_row(sql, [table], read).optional().map_err(told)
    }

    /// `table` may write saves of its story from now on, so no earlier build opens it again.
    pub fn may_save(&self, table: &str) -> Said<()> {
        self.change(|book| {
            book.execute(
                "UPDATE stories SET build = (SELECT build FROM tables WHERE id = ?1)
                 WHERE id = (SELECT story FROM tables WHERE id = ?1)",
                [table],
            )
        })
        .map(|_| ())
    }

    /// The table is ready at `link`: its story was played last by it. False when its account is
    /// being deleted meanwhile, and the table has to go.
    pub fn ready(&self, table: &str, link: &str, now: i64) -> Said<bool> {
        self.change(|book| {
            let put = book.execute(
                "UPDATE tables SET link = ?2 WHERE id = ?1
                 AND account IN (SELECT id FROM accounts WHERE deleting = 0)",
                [table, link],
            )?;
            if put == 0 {
                return Ok(false);
            }
            book.execute(
                "UPDATE stories SET last_table = ?1, last_played = ?2,
                     build = (SELECT build FROM tables WHERE id = ?1)
                 WHERE id = (SELECT story FROM tables WHERE id = ?1)",
                params![table, now],
            )?;
            book.execute(
                "UPDATE accounts SET tables_opened = tables_opened + 1
                 WHERE id = (SELECT account FROM tables WHERE id = ?1)",
                [table],
            )?;
            Ok(true)
        })
    }

    /// What `table` says of its story as it puts it away. A story that is over leaves the list, and
    /// its hero is from then on as it left them: one that is deleted leaves them as it found them.
    pub fn left(&self, table: &str, left: &GameLeft, now: i64) -> Said<()> {
        let hero = left.hero.as_ref().filter(|_| left.ended);
        let hero = hero.map(|hero| Ok::<_, String>((written(hero)?, hero.dead)));
        let hero = hero.transpose()?;
        self.change(|book| {
            if let Some((hero, dead)) = hero {
                book.execute(
                    "UPDATE heroes SET hero = ?2, dead = ?3 WHERE id = (
                         SELECT own_hero FROM stories JOIN tables ON stories.id = tables.story
                         WHERE tables.id = ?1 AND stories.deleting = 0 AND stories.ended = 0)",
                    params![table, hero, dead],
                )?;
            }
            book.execute(
                "UPDATE stories SET place = coalesce(?2, place), title = coalesce(?3, title),
                     ended = ended OR ?4, last_played = ?5
                 WHERE id = (SELECT story FROM tables WHERE id = ?1)",
                params![table, left.place, left.title, left.ended, now],
            )
        })
        .map(|_| ())
    }

    /// The table is gone.
    pub fn gone(&self, table: &str) -> Said<()> {
        self.change(|book| book.execute("DELETE FROM tables WHERE id = ?1", [table]))
            .map(|_| ())
    }

    /// Marks a story for deletion: it is off the list and never opens again. False when the account
    /// has no such story.
    pub fn delete_story(&self, account: &str, story: &str) -> Said<bool> {
        self.change(|book| {
            let sql = "UPDATE stories SET deleting = 1 WHERE account = ?1 AND id = ?2";
            Ok(book.execute(sql, [account, story])? > 0)
        })
    }

    /// Takes a deleted story out of the book, once nothing is kept for it. The request that began
    /// it stays spent, so a late copy of it begins nothing.
    pub fn forget_story(&self, story: &str) -> Said<()> {
        self.change(|book| {
            book.execute(
                "INSERT OR IGNORE INTO spent_requests (account, request)
                 SELECT account, request FROM stories WHERE id = ?1 AND deleting = 1",
                [story],
            )?;
            book.execute(
                "DELETE FROM stories WHERE id = ?1 AND deleting = 1",
                [story],
            )
        })
        .map(|_| ())
    }

    /// Marks an account for deletion (decision 0141's first step): its tokens open nothing, no table
    /// starts for it, and whoever it was is forgotten, so they may sign up anew at once.
    pub fn delete_account(&self, account: &str) -> Said<()> {
        self.change(|book| {
            book.execute("DELETE FROM tokens WHERE account = ?1", [account])?;
            book.execute(
                "UPDATE accounts SET deleting = 1, subject = NULL, email = NULL, name = NULL
                 WHERE id = ?1",
                [account],
            )?;
            Ok(())
        })
    }

    /// Takes a deleted account out of the book with its stories, once nothing is kept for it.
    pub fn forget_account(&self, account: &str) -> Said<()> {
        self.change(|book| {
            book.execute(
                "DELETE FROM accounts WHERE id = ?1 AND deleting = 1",
                [account],
            )
        })
        .map(|_| ())
    }

    /// What is marked for deletion and still here: an account, or an account and one story of it.
    pub fn deleting(&self) -> Said<Vec<(String, Option<String>)>> {
        let sql = "SELECT id, NULL FROM accounts WHERE deleting = 1
                   UNION ALL SELECT account, id FROM stories WHERE deleting = 1
                       AND account IN (SELECT id FROM accounts WHERE deleting = 0)";
        self.list(sql, [], |row| Ok((row.get(0)?, row.get(1)?)))
    }
}

fn table_of(row: &Row) -> rusqlite::Result<Table> {
    Ok(Table {
        id: row.get(0)?,
        account: row.get(1)?,
        story: row.get(2)?,
        link: row.get(3)?,
        build: row.get(4)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_older_book_is_brought_up_once() {
        let file = std::env::temp_dir().join(format!("nat20-book-{}.sqlite", std::process::id()));
        let _ = std::fs::remove_file(&file);
        Connection::open(&file)
            .unwrap()
            .execute_batch(TABLES)
            .unwrap();
        for _ in 0..2 {
            let book = Book::open(&file).unwrap();
            let asked = "SELECT COUNT(openings + build) FROM stories";
            let stories = book.lock().query_row(asked, (), |row| row.get::<_, u32>(0));
            assert_eq!(stories, Ok(0));
        }
    }
}
