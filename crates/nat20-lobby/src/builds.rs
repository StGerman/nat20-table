//! The builds of the table the cloud has had (CON-167). Every merge deploys one, and a friend's app is
//! as old as its last update, so an app is given the newest build that speaks its wires: the book
//! knows each build's image, and the host keeps the images that apps still ask for.

use rusqlite::{OptionalExtension, params};

use crate::{
    Lobby,
    book::{Book, Said, told},
    now,
};

/// How long after an app's last call the image it needs is kept, in seconds: a TestFlight build
/// runs for 90 days.
const KEPT: i64 = 90 * 24 * 60 * 60;

/// A build that was deployed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// Its age: a build that came later has a higher number. One that is deployed again keeps its
    /// own, so a story that a later build played stays shut to it.
    pub id: i64,
    /// Its image.
    pub image: String,
}

/// An image to keep for the apps that speak `wires`, or to let go.
#[derive(Debug, PartialEq, Eq)]
struct Keep {
    wires: String,
    image: Option<String>,
}

impl Book {
    /// The lobby runs `image`, which speaks `wires`: a deploy, unless it only woke up.
    pub fn deployed(&self, wires: &str, image: &str) -> Said<()> {
        self.change(|book| {
            book.execute(
                "INSERT INTO builds (wires, image, turn)
                 VALUES (?1, ?2, (SELECT coalesce(max(turn), 0) + 1 FROM builds))
                 ON CONFLICT (wires, image) DO UPDATE SET turn = excluded.turn
                 WHERE turn < (SELECT max(turn) FROM builds)",
                [wires, image],
            )
        })
        .map(|_| ())
    }

    /// The build deployed last of those that speak `wires`; of them all, without.
    pub fn build(&self, wires: Option<&str>) -> Said<Option<Build>> {
        let sql = "SELECT id, image FROM builds WHERE ?1 IS NULL OR wires = ?1
                   ORDER BY turn DESC LIMIT 1";
        let read = |row: &rusqlite::Row| {
            Ok(Build {
                id: row.get(0)?,
                image: row.get(1)?,
            })
        };
        let book = self.lock();
        book.query_row(sql, [wires], read).optional().map_err(told)
    }

    /// Whether the build `id` speaks `wires`.
    pub fn speaks(&self, id: i64, wires: &str) -> Said<bool> {
        let sql = "SELECT EXISTS (SELECT 1 FROM builds WHERE id = ?1 AND wires = ?2)";
        let book = self.lock();
        book.query_row(sql, params![id, wires], |row| row.get(0))
            .map_err(told)
    }

    /// An app that speaks `wires` asked for a table.
    fn asked_with(&self, wires: &str, now: i64) -> Said<()> {
        self.change(|book| {
            book.execute(
                "INSERT INTO apps (wires, asked) VALUES (?1, ?2)
                 ON CONFLICT (wires) DO UPDATE SET asked = excluded.asked",
                params![wires, now],
            )
        })
        .map(|_| ())
    }

    /// What has to change in the images that are kept. The one deployed last needs nobody: the lobby runs it.
    fn to_keep(&self, now: i64) -> Said<Vec<Keep>> {
        let sql = "SELECT wires, want FROM (
                       SELECT wires, kept, CASE WHEN asked > ?1 AND wires IS NOT (
                           SELECT wires FROM builds ORDER BY turn DESC LIMIT 1) THEN (
                           SELECT image FROM builds WHERE builds.wires = apps.wires
                           ORDER BY turn DESC LIMIT 1) END AS want
                       FROM apps)
                   WHERE want IS NOT kept ORDER BY wires";
        self.list(sql, [now - KEPT], |row| {
            Ok(Keep {
                wires: row.get(0)?,
                image: row.get(1)?,
            })
        })
    }

    fn keeps(&self, keep: &Keep) -> Said<()> {
        let sql = "UPDATE apps SET kept = ?2 WHERE wires = ?1";
        self.change(|book| book.execute(sql, params![keep.wires, keep.image]))
            .map(|_| ())
    }
}

impl Lobby {
    /// The build for an app that speaks `wires`; for one that does not say, the newest.
    pub(crate) fn build_for(&self, wires: Option<&str>) -> Said<Option<Build>> {
        let build = self.book.build(wires)?;
        if let (Some(wires), Some(_)) = (wires, &build) {
            self.book.asked_with(wires, now())?;
        }
        Ok(build)
    }

    /// Has the host keep the image of every older app that still asks, and no other.
    pub async fn keep_builds(&self) -> Said<()> {
        for keep in self.book.to_keep(now())? {
            self.games.keep(&keep.wires, keep.image.as_deref()).await?;
            self.book.keeps(&keep)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_image_is_kept_while_an_app_asks_for_it() {
        // A folder of its own: the book closes the one it lies in to everybody else.
        let home = std::env::temp_dir().join(format!("nat20-builds-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let book = Book::open(&home.join("lobby.sqlite")).unwrap();
        let keep = |image: Option<&str>| Keep {
            wires: "old".into(),
            image: image.map(Into::into),
        };
        book.deployed("old", "one").unwrap();
        book.asked_with("old", 1000).unwrap();
        // The lobby runs it.
        assert_eq!(book.to_keep(1000).unwrap(), []);
        book.deployed("new", "two").unwrap();
        assert_eq!(book.to_keep(1000).unwrap(), [keep(Some("one"))]);
        book.keeps(&keep(Some("one"))).unwrap();
        assert_eq!(book.to_keep(1000 + KEPT - 1).unwrap(), []);
        assert_eq!(book.to_keep(1000 + KEPT).unwrap(), [keep(None)]);
    }
}
