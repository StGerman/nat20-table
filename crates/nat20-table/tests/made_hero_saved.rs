//! CON-92: a closed arrivals book saves the hero it made, no model. The book's own clerk runs a
//! whole visit, `save_made` writes `characters/<id>/` (build and header) at level 2, the hero is
//! found by the same scan as the companions, a second hero of the same name gets `_2`, and
//! four saved at once take four folders.
//!
//! One test in its own binary: it points `NAT20_CHARACTERS_DIR` at a temporary folder.

use std::path::Path;

use nat20_table::arrivals::{Answer, Book, ByTheBook, Lang, script};
use nat20_table::made_hero;
use serde_json::Value;

#[tokio::test]
async fn a_closed_book_saves_its_hero_at_level_two() {
    let dir = std::env::temp_dir().join(format!("made-hero-saved-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    // SAFETY: the only test in this binary, so no other thread reads the environment.
    unsafe { std::env::set_var(nat20_api_server::paths::CHARACTERS_DIR_VAR, &dir) };

    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let book = Book::read(&repo).expect("the book");
    let answers = vec![("that_you".to_string(), Answer::Pick(0))];
    let (_, made) = script(&book, Lang::En, &mut ByTheBook, &answers)
        .await
        .expect("the book closes");

    let saved = made_hero::save_made(&made).expect("saved");
    assert_eq!(saved.dir, dir.join(&saved.id));
    assert!(saved.refused.is_empty(), "{:?}", saved.refused);
    let build: Value =
        serde_json::from_str(&std::fs::read_to_string(saved.dir.join("build.json")).unwrap())
            .unwrap();
    assert_eq!(build["level"], 2, "{build}");
    let card = std::fs::read_to_string(saved.dir.join("character.md")).unwrap();
    assert!(card.contains(&made.name), "{card}");
    assert!(
        nat20_api_server::paths::find_build(&saved.id).is_ok(),
        "the scan finds {}",
        saved.id
    );

    let again = made_hero::save_made(&made).expect("saved again");
    assert_eq!(again.id, format!("{}_2", saved.id));

    // Four books with the same name closing at once take four folders.
    let at_once: Vec<String> = std::thread::scope(|s| {
        let all: Vec<_> = (0..4)
            .map(|_| s.spawn(|| made_hero::save_made(&made).expect("saved at once").id))
            .collect();
        all.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut distinct = at_once.clone();
    distinct.sort();
    distinct.dedup();
    assert_eq!(distinct.len(), 4, "{at_once:?}");
    let _ = std::fs::remove_dir_all(&dir);
}
