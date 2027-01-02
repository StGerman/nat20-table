//! A cloud story off its Machine, piece by piece (CON-76, CON-150; saves design §6). After every
//! beat the Machine puts one object into the story's folder in S3: what its files have gained since
//! the piece before. The pieces of one opening, laid down in their order, are the run's folder as
//! it was, so the next Machine opens the story as a Mac's server opens one of its own.
//!
//! - The first piece of an opening holds everything, so an opening needs no other.
//! - A piece S3 did not take is no piece: the next one holds what it held.
//! - A credential in a file is masked before it leaves ([`nat20_table::secrets`], spec R8). The
//!   story's own tokens are in no piece; each opening gives new ones (R9).

use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    time::SystemTime,
};

use nat20_seat_contract::{TableSource, UploadForm};
use nat20_table::{
    save::SAVE_JSON,
    secrets,
    stories::{Shelf, Story},
    token,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// The runs' folder in the Machine's home.
pub const RUNS: &str = "runs";

/// The stories' folder in the Machine's home.
pub const STORIES: &str = "stories";

/// The made heroes' folder in the Machine's home: the story's party is saved beside its hero.
pub const CHARACTERS: &str = "characters";

/// One object in S3.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Piece {
    /// What the files gained.
    pub files: Vec<Gained>,
    /// The files that are gone.
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub gone: BTreeSet<String>,
    /// The story, while it can be opened again.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Kept>,
}

/// What one file gained.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gained {
    /// The file: `runs/<run>/<name>`, or `characters/<hero>/<name>`.
    pub path: String,
    /// The length it had before; what it holds after that is `text`.
    pub from: u64,
    /// The rest of it.
    pub text: String,
}

/// A story as the table server keeps it ([`Story`]), without its tokens and the Machine's paths.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kept {
    /// The run's folder, in the runs' folder.
    pub run: String,
    /// [`Story::openings`].
    pub openings: u64,
    /// [`Story::outdated`].
    pub outdated: bool,
    /// [`Story::title`].
    pub title: String,
    /// [`Story::source`].
    pub source: TableSource,
}

/// How a file was when it was last looked at.
type Stamp = (u64, Option<SystemTime>);

fn stamp(path: &Path) -> Option<Stamp> {
    let file = fs::metadata(path).ok()?;
    Some((file.len(), file.modified().ok()))
}

/// What S3 has of a file.
#[derive(Debug, Clone)]
struct Sent {
    stamp: Option<Stamp>,
    length: usize,
    hash: [u8; 32],
}

/// The pieces of this opening.
pub struct Pieces {
    home: PathBuf,
    /// What S3 has, by path.
    sent: BTreeMap<String, Sent>,
    /// The story it has.
    story: Option<Kept>,
    /// The saves as they were at the last piece.
    saves: BTreeMap<String, Stamp>,
    /// The number of the last piece.
    last: u32,
    /// The piece after it, as it was sent, while S3 has not said that it has it.
    unsure: Option<(Vec<u8>, After)>,
}

/// What a piece that arrived leaves S3 with.
struct After {
    sent: BTreeMap<String, Sent>,
    story: Option<Kept>,
    saves: BTreeMap<String, Stamp>,
}

impl Pieces {
    /// Of the table server whose home is `home`; S3 has none yet.
    pub fn new(home: PathBuf) -> Self {
        Self {
            home,
            sent: BTreeMap::new(),
            story: None,
            saves: BTreeMap::new(),
            last: 0,
            unsure: None,
        }
    }

    /// Whether a save was written since the last piece: another beat is played, or a scene opened.
    pub fn due(&self) -> bool {
        self.saves() != self.saves
    }

    /// Uploads what the files gained with `form`.
    ///
    /// An upload that failed or was cut short may still arrive, so the piece under its name never
    /// changes: it goes again as it was, and what the files gained since is the piece after it.
    pub async fn send(&mut self, http: &reqwest::Client, form: &UploadForm) -> Result<(), String> {
        self.put(http, form).await?;
        if let Some((piece, after)) = self.next()? {
            let piece = serde_json::to_vec(&piece).map_err(|e| e.to_string())?;
            self.unsure = Some((piece, after));
        }
        self.put(http, form).await
    }

    async fn put(&mut self, http: &reqwest::Client, form: &UploadForm) -> Result<(), String> {
        let Some((piece, _)) = &self.unsure else {
            return Ok(());
        };
        let name = format!("{}{:05}.json", form.folder, self.last + 1);
        upload(http, form, &name, piece).await?;
        self.last += 1;
        if let Some((_, after)) = self.unsure.take() {
            (self.sent, self.story, self.saves) = (after.sent, after.story, after.saves);
        }
        Ok(())
    }

    fn saves(&self) -> BTreeMap<String, Stamp> {
        let mut saves = BTreeMap::new();
        for path in record(&self.home) {
            if path.ends_with(SAVE_JSON)
                && let Some(stamp) = stamp(&self.home.join(&path))
            {
                saves.insert(path, stamp);
            }
        }
        saves
    }

    /// The next piece, when there is anything to say.
    ///
    /// A story that ends leaves the shelf before its saves go. One still there, unchanged, when the
    /// files are read had its saves all that time; else a piece could say that a story whose saves
    /// are gone goes on.
    fn next(&self) -> Result<Option<(Piece, After)>, String> {
        for _ in 0..3 {
            let story = kept(&self.home);
            let next = self.gained(story.clone())?;
            if kept(&self.home) == story {
                return Ok(next);
            }
        }
        Err("the story changes while it is read".into())
    }

    /// What the files gained, with `story` as it stands.
    fn gained(&self, story: Option<Kept>) -> Result<Option<(Piece, After)>, String> {
        let saves = self.saves();
        let (mut gained, mut sent) = (Vec::new(), BTreeMap::new());
        // The saves first: each names how long the record's files were, and those only grow. The
        // record is looked up once the saves are read, or a file they name could be missing.
        let found = |saves: bool| {
            let found = record(&self.home).into_iter();
            found.filter(move |path| path.ends_with(SAVE_JSON) == saves)
        };
        for path in [true, false].into_iter().flat_map(found) {
            let before = self.sent.get(&path);
            let file = self.home.join(&path);
            let now = stamp(&file);
            if let Some(before) = before.filter(|before| before.stamp == now) {
                sent.insert(path, before.clone());
                continue;
            }
            let mut bytes = fs::read(&file).map_err(|e| format!("{path}: {e}"))?;
            if path.ends_with(".jsonl") {
                // A line that is being written goes with the next piece.
                let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
                bytes.truncate(whole);
            }
            let from = before.map_or(0, |before| {
                let same = bytes.get(..before.length);
                let same =
                    same.is_some_and(|same| <[u8; 32]>::from(Sha256::digest(same)) == before.hash);
                if same { before.length } else { 0 }
            });
            let text = std::str::from_utf8(&bytes[from..]).map_err(|e| format!("{path}: {e}"))?;
            if before.is_none_or(|before| before.length != bytes.len() || from == 0) {
                gained.push(Gained {
                    path: path.clone(),
                    from: from as u64,
                    text: secrets::mask(text).into_owned(),
                });
            }
            let (length, hash) = (bytes.len(), Sha256::digest(&bytes).into());
            sent.insert(
                path,
                Sent {
                    stamp: now,
                    length,
                    hash,
                },
            );
        }
        let gone: BTreeSet<String> = self.sent.keys().cloned().collect();
        let gone: BTreeSet<String> = gone.into_iter().filter(|p| !sent.contains_key(p)).collect();
        if gained.is_empty() && gone.is_empty() && story == self.story {
            return Ok(None);
        }
        let piece = Piece {
            files: gained,
            gone,
            story: story.clone(),
        };
        Ok(Some((piece, After { sent, story, saves })))
    }
}

/// The files of the story at `home`.
fn record(home: &Path) -> Vec<String> {
    let of = |folder: &str| {
        let found = files(&home.join(folder)).into_iter();
        let found = found.filter(|path| !path.ends_with(".lock"));
        let found = found.map(|path| format!("{folder}/{path}"));
        found.collect::<Vec<_>>()
    };
    [of(RUNS), of(CHARACTERS)].concat()
}

/// The files under `folder`, each by its path in it; one that is still being written beside its
/// place is none.
fn files(folder: &Path) -> Vec<String> {
    fn walk(folder: &Path, under: &str, found: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(folder) else {
            return;
        };
        for entry in entries.filter_map(Result::ok) {
            let name = entry.file_name();
            let Some(name) = name.to_str() else { continue };
            let path = format!("{under}{name}");
            if entry.path().is_dir() {
                walk(&entry.path(), &format!("{path}/"), found);
            } else if !name.ends_with(".new") {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    walk(folder, "", &mut found);
    found.sort();
    found
}

/// The one story of the table server at `home`.
fn kept(home: &Path) -> Option<Kept> {
    let story = Shelf::new(home.join(STORIES)).stories().pop()?;
    Some(Kept {
        run: story.name().to_owned(),
        openings: story.openings,
        outdated: story.outdated,
        title: story.title,
        source: story.source,
    })
}

/// Sends `piece` as `name` with `form`.
async fn upload(
    http: &reqwest::Client,
    form: &UploadForm,
    name: &str,
    piece: &[u8],
) -> Result<(), String> {
    let edge = token::fresh();
    let mut body = Vec::with_capacity(piece.len() + 4096);
    let fields = form
        .fields
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()));
    for (field, value) in std::iter::once(("key", name)).chain(fields) {
        let part = format!(
            "--{edge}\r\nContent-Disposition: form-data; name=\"{field}\"\r\n\r\n{value}\r\n"
        );
        body.extend(part.bytes());
    }
    // The file is the form's last field, or S3 passes over what comes after it.
    let head = format!(
        "--{edge}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"piece\"\r\n\
         Content-Type: application/json\r\n\r\n"
    );
    body.extend(head.bytes());
    body.extend(piece);
    body.extend(format!("\r\n--{edge}--\r\n").bytes());
    let asked = http
        .post(&form.url)
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={edge}"),
        )
        .timeout(std::time::Duration::from_secs(30))
        .body(body);
    let silent = |e: reqwest::Error| format!("S3 does not answer: {}", e.without_url());
    let answer = asked.send().await.map_err(silent)?;
    let status = answer.status();
    status
        .is_success()
        .then_some(())
        .ok_or_else(|| format!("S3 did not take {name}: {status}"))
}

/// Reads the pieces behind `links`, in their order.
pub async fn fetch(http: &reqwest::Client, links: &[String]) -> Result<Vec<Piece>, String> {
    let mut pieces = Vec::with_capacity(links.len());
    for some in links.chunks(16) {
        let mut going = Vec::new();
        for link in some {
            let asked = http.get(link).timeout(std::time::Duration::from_secs(30));
            going.push(tokio::spawn(async move {
                let answer = asked.send().await?.error_for_status()?;
                answer.json::<Piece>().await
            }));
        }
        for piece in going {
            let piece = piece.await.map_err(|e| e.to_string())?;
            let piece = piece.map_err(|e| format!("a piece did not come: {}", e.without_url()));
            pieces.push(piece?);
        }
    }
    Ok(pieces)
}

/// What the pieces of a story left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Laid {
    /// Nothing yet: the story begins.
    Nothing,
    /// A story to open again.
    Waits,
    /// A story that was told to its end.
    Over,
}

/// Lays `pieces` down in `home`, and gives what they left there. An error when they don't follow
/// one another: nothing is opened from half a record.
pub fn lay(pieces: Vec<Piece>, home: &Path) -> Result<Laid, String> {
    let none = pieces.is_empty();
    let mut story = None;
    for piece in pieces {
        for file in &piece.files {
            let path = within(home, &file.path)?;
            lay_one(&path, file).map_err(|e| format!("{}: {e}", file.path))?;
        }
        for gone in &piece.gone {
            let path = within(home, gone)?;
            fs::remove_file(path).map_err(|e| format!("{gone}: {e}"))?;
        }
        story = piece.story;
    }
    let Some(story) = story else {
        // A table has its story on the shelf before its first save, and off it only at the end.
        return Ok(if none { Laid::Nothing } else { Laid::Over });
    };
    let run_dir = within(&home.join(RUNS), &story.run)?;
    Shelf::new(home.join(STORIES)).write(&Story {
        table: 1,
        seat_token: token::fresh(),
        relay_token: token::fresh(),
        run_dir: std::path::absolute(run_dir).map_err(|e| e.to_string())?,
        openings: story.openings,
        outdated: story.outdated,
        title: story.title,
        source: story.source,
    })?;
    Ok(Laid::Waits)
}

/// `path` in `folder`, and nowhere else.
fn within(folder: &Path, path: &str) -> Result<PathBuf, String> {
    let path = Path::new(path);
    let plain = path
        .components()
        .all(|part| matches!(part, Component::Normal(_)));
    plain
        .then(|| folder.join(path))
        .ok_or_else(|| format!("{} is no place in a record", path.display()))
}

fn lay_one(path: &Path, gained: &Gained) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let mut file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)?;
    if file.metadata()?.len() < gained.from {
        return Err(std::io::Error::other("a piece before this one is missing"));
    }
    file.set_len(gained.from)?;
    file.seek(SeekFrom::Start(gained.from))?;
    file.write_all(gained.text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_table::save::SCENE_SAVE_JSON;

    fn home(name: &str) -> PathBuf {
        let home = std::env::temp_dir().join(format!("nat20-pieces-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&home);
        fs::create_dir_all(home.join(RUNS).join("mill-1")).unwrap();
        home
    }

    fn write(home: &Path, name: &str, text: &str) {
        fs::write(home.join(RUNS).join("mill-1").join(name), text).unwrap();
    }

    fn take(pieces: &mut Pieces) -> Piece {
        let (piece, after) = pieces.next().unwrap().unwrap();
        (pieces.sent, pieces.story, pieces.saves) = (after.sent, after.story, after.saves);
        piece
    }

    fn all(home: &Path) -> Vec<(String, String)> {
        let read = |path: String| {
            let text = fs::read_to_string(home.join(&path)).unwrap();
            (path, text)
        };
        record(home).into_iter().map(read).collect()
    }

    #[test]
    fn the_pieces_laid_down_are_the_folder() {
        let from = home("from");
        let mut pieces = Pieces::new(from.clone());
        assert!(!pieces.due());
        write(&from, "engine-log.jsonl", "{\"a\":1}\n");
        write(&from, SAVE_JSON, "{\"beat\":1}");
        let hero = from.join(CHARACTERS).join("wren");
        fs::create_dir_all(&hero).unwrap();
        fs::write(hero.join("party.json"), "{}").unwrap();
        fs::write(hero.join("party.lock"), "").unwrap();
        assert!(pieces.due());
        let first = take(&mut pieces);
        let names: Vec<&str> = first.files.iter().map(|f| f.path.as_str()).collect();
        assert!(names.contains(&"characters/wren/party.json"), "{names:?}");
        assert!(
            !names.iter().any(|name| name.ends_with(".lock")),
            "{names:?}"
        );
        assert!(!pieces.due());
        assert!(pieces.next().unwrap().is_none());

        // The log grows, half a line of it unfinished; the save is another; a file goes.
        write(&from, "engine-log.jsonl", "{\"a\":1}\n{\"b\":2}\n{\"c\"");
        write(&from, SAVE_JSON, "{\"beat\":2, \"more\":true}");
        write(&from, SCENE_SAVE_JSON, "{}");
        let second = take(&mut pieces);
        let log = second.files.iter().find(|f| f.path.ends_with("log.jsonl"));
        let log = log.unwrap();
        assert_eq!((log.from, log.text.as_str()), (8, "{\"b\":2}\n"));
        fs::remove_file(from.join(RUNS).join("mill-1").join(SCENE_SAVE_JSON)).unwrap();
        write(
            &from,
            "engine-log.jsonl",
            "{\"a\":1}\n{\"b\":2}\n{\"c\":3}\n",
        );
        let third = take(&mut pieces);
        assert_eq!(third.gone.len(), 1);

        let to = home("to");
        let laid = lay(vec![first.clone(), second, third.clone()], &to);
        assert_eq!(laid, Ok(Laid::Over), "no story is on the shelf");
        assert_eq!(lay(Vec::new(), &home("none")), Ok(Laid::Nothing));
        assert_eq!(all(&to), all(&from));
        // One that is missing in the middle opens nothing.
        let to = home("hole");
        assert!(lay(vec![first, third], &to).is_err());
    }

    /// S3 that takes what is sent to it, and answers the first upload with an error all the same.
    async fn forgetful(taken: std::sync::Arc<std::sync::Mutex<Vec<String>>>) -> String {
        let line = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let at = format!("http://{}", line.local_addr().unwrap());
        let app = axum::Router::new().fallback(move |body: String| {
            let mut taken = taken.lock().unwrap();
            // Without the edge, which is another each time.
            let edge = body.lines().next().unwrap().to_owned();
            taken.push(body.replace(&edge, ""));
            let first = taken.len() == 1;
            async move {
                match first {
                    true => axum::http::StatusCode::SERVICE_UNAVAILABLE,
                    false => axum::http::StatusCode::NO_CONTENT,
                }
            }
        });
        tokio::spawn(async move { axum::serve(line, app).await });
        at
    }

    #[tokio::test]
    async fn a_piece_that_may_have_arrived_goes_again_as_it_was() {
        let from = home("unsure");
        let taken = std::sync::Arc::default();
        let form = UploadForm {
            url: forgetful(std::sync::Arc::clone(&taken)).await,
            folder: "accounts/a/s/00001/".into(),
            fields: BTreeMap::new(),
        };
        let (http, mut pieces) = (
            nat20_table::http::client().unwrap(),
            Pieces::new(from.clone()),
        );
        write(&from, SAVE_JSON, "{\"beat\":1}");
        assert!(pieces.send(&http, &form).await.is_err());
        write(&from, SAVE_JSON, "{\"beat\":2, \"more\":true}");
        pieces.send(&http, &form).await.unwrap();
        assert!(!pieces.due());
        let taken = taken.lock().unwrap();
        assert_eq!(taken.len(), 3);
        assert_eq!(taken[0], taken[1]);
        assert!(taken[1].contains("/00001.json") && !taken[1].contains("more"));
        assert!(taken[2].contains("/00002.json") && taken[2].contains("more"));
    }

    #[test]
    fn a_piece_writes_in_its_folder_only() {
        for path in ["../x", "/etc/x", "a/../../x"] {
            let piece = Piece {
                files: vec![Gained {
                    path: path.into(),
                    from: 0,
                    text: String::new(),
                }],
                ..Piece::default()
            };
            assert!(lay(vec![piece], &home("out")).is_err(), "{path}");
        }
    }
}
