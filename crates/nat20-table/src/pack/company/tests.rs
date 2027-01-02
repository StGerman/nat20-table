//! A small pack seated by role, and each way it breaks a check of `pack load` (CON-153; design
//! `docs/design/prologue-party-and-handoff-design.md` §5).

use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::*;
use crate::pack::load::{LoadReport, load_pack_with};
use crate::pack::places::{scene_places, write_pack_places};
use crate::pack::read::{pack_world, read_skeleton, read_text_scenes};

/// The paper the companion at the gate reads aloud: the scene's text and the reader's note.
const PAPER: &str =
    "> “We, the Undersigned, take the hand who marks below into our company.\n> Equal shares.”";

/// A studio in the temp folder: the small pack, the Mill beside it, the world, and a copy of
/// the four companions whose cards have their route notes and whose headers all have a pronoun.
pub(crate) struct Small {
    root: PathBuf,
}

impl Small {
    pub(crate) fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("nat20-company-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let studio = crate::pack::studio();
        let small = Self { root };
        let dir = small.pack();
        std::fs::create_dir_all(dir.join("scenes")).expect("the pack's folders");
        std::fs::create_dir_all(dir.join("prose/npcs")).expect("the pack's folders");
        for (folder, to) in [
            ("lore", "lore"),
            ("worlds", "worlds"),
            ("scenarios/the_silent_mill", "scenarios/the_silent_mill"),
        ] {
            std::os::unix::fs::symlink(studio.join(folder), small.root.join(to)).expect("linked");
        }
        let skeleton = json!({
            "format_version": 2, "id": "the_first_hour", "title": "The first hour",
            "licence": "CC-BY-NC-4.0", "credit": "nat20-table contributors",
            "prose": ["prose/adventure.md"],
            "site": {"map": "wend", "place": "midwend"},
            "then": "the_silent_mill",
            "npcs": [{"id": "show_owner", "role": "left", "prose": "prose/npcs/show_owner.md",
                      "stat_block": "knight_of_the_show"}],
            "stat_blocks": [{"id": "knight_of_the_show", "monster": "commoner", "side": "neutral"}],
            "scenes": [{"id": "p1_quay"}, {"id": "p2_gate"}, {"id": "p3_yard"}],
        });
        small.write("adventure.json", &skeleton.to_string());
        small.write("prose/adventure.md", "The hero's first hour.\n");
        small.write(
            "prose/npcs/show_owner.md",
            "Owns the show; left the company.\n",
        );
        small.write(
            "scenes/p1_quay.md",
            "---\nplace: cork_outer_quay\ntitle: The outer quay\nmatters: What is there.\ncompany: []\nendings:\n  - {id: off_the_island, xp: 50}\n---\n\nThe quay.\n",
        );
        small.write(
            "scenes/p2_gate.md",
            &format!(
                "---\nplace: wendmouth_quay_gate\ntitle: The gate\nmatters: What is there.\ncompany: [saltmouth]\nendings:\n  - {{id: signed, xp: 50, remember: signed_the_paper}}\n---\n\nThe gate.\n\n{PAPER}\n"
            ),
        );
        small.write(
            "scenes/p3_yard.md",
            "---\nplace: halfway_yard\ntitle: The yard\nmatters: What is there.\ncompany: [saltmouth, halfway]\nhere: [show_owner]\nendings:\n  - {id: yard_won, xp: 200, remember: yard_won}\n  - {id: yard_lost, xp: 250, remember: yard_lost}\ncloses: [yard_lost]\n---\n\nThe yard.\n",
        );
        for companion in &made_hero::COMPANY {
            small.companion(&studio, companion.handle);
        }
        small
    }

    /// Copies one companion's folder, gives the header a pronoun where it has none, and writes
    /// both notes for each other route in place of the card's own (a real card keeps the notes
    /// of the pack that is played); Kit's notes until the green hold the paper.
    fn companion(&self, studio: &Path, id: &str) {
        let to = self.characters().join(id);
        std::fs::create_dir_all(&to).expect("the companion's folder");
        let from = studio.join("characters").join(id);
        std::fs::copy(from.join("build.json"), to.join("build.json")).expect("the build");
        let written = std::fs::read_to_string(from.join("character.md")).expect("the card");
        let mut card = without_route_notes(&written);
        if !card.contains("\npronouns:") {
            card = card.replacen("\nlook:", "\npronouns: he/him\nlook:", 1);
        }
        for other in made_hero::COMPANY.iter().filter(|c| c.handle != id) {
            let who = other.handle;
            let paper = if id == "kit" { PAPER } else { "" };
            card.push_str(&format!(
                "\n## Route {who}: until the green\n\n{who} left this autumn.\n\n{paper}\n\n## Route {who}: after\n\nThe new hand has {who}'s place.\n"
            ));
        }
        std::fs::write(to.join("character.md"), card).expect("the card");
    }

    pub(crate) fn pack(&self) -> PathBuf {
        self.root.join("scenarios/the_first_hour")
    }

    pub(crate) fn characters(&self) -> PathBuf {
        self.root.join("characters")
    }

    fn write(&self, file: &str, text: &str) {
        std::fs::write(self.pack().join(file), text).expect("written");
    }

    /// Rewrites a file of the pack.
    pub(crate) fn edit(&self, file: &str, change: impl Fn(&str) -> String) {
        let at = self.pack().join(file);
        let text = std::fs::read_to_string(&at).expect("the file");
        std::fs::write(at, change(&text)).expect("written");
    }

    /// Rewrites the skeleton.
    pub(crate) fn skeleton(&self, change: impl Fn(&mut Value)) {
        self.edit("adventure.json", |text| {
            let mut skeleton: Value = serde_json::from_str(text).expect("the skeleton");
            change(&mut skeleton);
            skeleton.to_string()
        });
    }

    /// Rewrites a companion's card.
    fn card(&self, id: &str, change: impl Fn(&str) -> String) {
        let at = self.characters().join(id).join("character.md");
        let text = std::fs::read_to_string(&at).expect("the card");
        std::fs::write(at, change(&text)).expect("written");
    }

    /// Writes the scene files as `pack places` does, then loads the pack.
    pub(crate) fn load(&self) -> LoadReport {
        let dir = self.pack();
        if let Ok(adventure) = read_skeleton(&dir)
            && let Some(world) = pack_world(&dir, &adventure)
        {
            let text = read_text_scenes(&dir).expect("the scenes read");
            write_pack_places(&dir, &world, &scene_places(&adventure, &text))
                .expect("the scene files");
        }
        load_pack_with(&dir, &self.characters())
    }

    /// The load's problems that hold `word`; the test fails when there is none.
    fn broken(&self, word: &str) -> Vec<String> {
        let report = self.load();
        let found: Vec<String> = report
            .problems
            .iter()
            .filter(|p| p.contains(word))
            .cloned()
            .collect();
        assert!(!found.is_empty(), "no problem holds {word:?}: {report:#?}");
        found
    }
}

impl Drop for Small {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The small pack loads on all four routes, and its scene files place no party.
#[test]
fn a_pack_seated_by_role_loads_on_every_route() {
    let small = Small::new("good");
    let report = small.load();
    assert!(report.problems.is_empty(), "{report:#?}");
    assert_eq!(report.loaded, ["p1_quay", "p2_gate", "p3_yard"]);
    let first: Value = read_json(&small.pack().join("scenes/p1_quay.json")).expect("the file");
    assert!(first.get("creatures").is_none(), "{first}");
}

/// The routes are the four who may have left, and the party grows as the headers say.
#[test]
fn a_route_stands_the_hero_then_one_then_three() {
    let routes = routes();
    let left: Vec<&str> = routes.iter().map(|(_, r)| r.left).collect();
    assert_eq!(left, ["bren", "torva", "kit", "ilsa"]);
    let (trade, route) = &routes[0];
    assert_eq!(*trade, "fighter");
    assert_eq!(standing(&[], route), ["bren"]);
    assert_eq!(standing(&[Role::Saltmouth], route), ["bren", "kit"]);
    assert_eq!(
        standing(&[Role::Saltmouth, Role::Halfway], route),
        ["bren", "kit", "torva", "ilsa"]
    );
}

/// S1: one header without `company` in a pack seated by role.
#[test]
fn every_header_says_who_stands() {
    let small = Small::new("s1");
    small.edit("scenes/p1_quay.md", |t| t.replace("company: []\n", ""));
    small.broken("scenes/p1_quay.md has no company");
}

/// S2: a role that stood is left out later.
#[test]
fn a_role_that_stands_stays() {
    let small = Small::new("s2");
    small.edit("scenes/p3_yard.md", |t| {
        t.replace("company: [saltmouth, halfway]", "company: [halfway]")
    });
    small.broken("scenes/p3_yard.md company leaves out saltmouth, who stands since p2_gate");
}

/// O1: no entry with `role: left`, two of them, one with a name of its own, a companion with no
/// pronoun, and `role: left` in a pack no header of which has `company`.
#[test]
fn the_one_who_left_is_one_nameless_entry_with_a_pronoun() {
    let small = Small::new("o1-none");
    small.skeleton(|s| {
        s["npcs"][0]
            .as_object_mut()
            .expect("the entry")
            .remove("role");
        s["npcs"][0]["name"] = json!("The owner");
    });
    small.broken("no npc has role left, and the pack is seated by role");

    let small = Small::new("o1-two");
    small.skeleton(|s| {
        let mut second = s["npcs"][0].clone();
        second["id"] = json!("second_owner");
        s["npcs"].as_array_mut().expect("npcs").push(second);
    });
    small.write("prose/npcs/second_owner.md", "Another.\n");
    small.broken("npcs show_owner, second_owner all have role left");

    let small = Small::new("o1-name");
    small.skeleton(|s| s["npcs"][0]["name"] = json!("Sir Bren"));
    small.broken("npcs.0.role: the one who left has no person, name, name_ru or names of its own");

    let small = Small::new("o1-pronoun");
    small.card("torva", |t| {
        let line = t
            .lines()
            .find(|l| l.starts_with("pronouns:"))
            .expect("a pronoun");
        t.replacen(&format!("{line}\n"), "", 1)
    });
    small.broken("characters/torva/character.md has no pronouns");

    let small = Small::new("o1-unseated");
    for scene in ["p1_quay", "p2_gate", "p3_yard"] {
        small.edit(&format!("scenes/{scene}.md"), |t| {
            let line = t
                .lines()
                .find(|l| l.starts_with("company:"))
                .expect("company");
            t.replacen(&format!("{line}\n"), "", 1)
        });
    }
    small.broken("npc show_owner has role left, and no header of the pack has company");
}

/// O2: an NPC and a stat block under a companion's handle, and a scene file that places one.
#[test]
fn nothing_has_a_companions_handle() {
    let small = Small::new("o2");
    small.skeleton(|s| {
        s["npcs"][0]["id"] = json!("bren");
        s["stat_blocks"][0]["id"] = json!("kit");
        s["npcs"][0]["stat_block"] = json!("kit");
    });
    small.edit("scenes/p3_yard.md", |t| {
        t.replace("here: [show_owner]", "here: [bren]")
    });
    small.broken("npc bren has a companion's handle");
    small.broken("stat_blocks kit has a companion's handle");

    // A file written before the pack was seated by role still places the world's table.
    let small = Small::new("o2-placed");
    let report = small.load();
    assert!(report.problems.is_empty(), "{report:#?}");
    let file = small.pack().join("scenes/p1_quay.json");
    let mut scene: Value = read_json(&file).expect("the file");
    scene["creatures"] = json!([{"handle": "torva", "pregen": "barbarian_l2", "side": "party",
        "control": "client", "at": {"kind": "anchor", "anchor": "boat_steps"}}]);
    std::fs::write(&file, scene.to_string()).expect("written");
    let problems = problems_of(&small.pack(), &small.characters());
    assert!(
        problems
            .iter()
            .any(|p| p.starts_with("scenes/p1_quay.json places torva")),
        "{problems:#?}"
    );
}

/// `closes` names an ending of another scene, and one twice.
#[test]
fn closes_names_endings_of_its_own_scene() {
    let small = Small::new("closes");
    small.edit("scenes/p3_yard.md", |t| {
        t.replace(
            "closes: [yard_lost]",
            "closes: [signed, yard_lost, yard_lost]",
        )
    });
    small.broken("scenes/p3_yard.md closes: signed is no ending of this scene");
    small.broken("scenes/p3_yard.md closes: yard_lost is listed twice");
}

/// A skeleton with no site: in no world, so it lists its own party.
fn unsited(skeleton: &mut Value) {
    skeleton
        .as_object_mut()
        .expect("the skeleton")
        .remove("site");
    skeleton["party"] = json!([{"handle": "bren", "seat": "human"}]);
}

/// H2: endings that remember deeds, and no site.
#[test]
fn a_pack_whose_endings_write_deeds_has_a_site() {
    let small = Small::new("h2");
    small.skeleton(unsited);
    small.broken("scenes/p2_gate.md has an ending that remembers a deed, and the pack has no site");
    small.broken("then: the_silent_mill follows only a pack with a site");
}

/// `then`: a pack that is not there, one on another map, and one whose first scene does not
/// stand the four.
#[test]
fn then_names_a_pack_of_this_map_that_stands_the_four() {
    let small = Small::new("then-none");
    small.skeleton(|s| s["then"] = json!("no_such_pack"));
    small.broken("then: pack no_such_pack does not read");

    // A copy of the small pack that plays in no world.
    let small = Small::new("then-map");
    small.second_hour(unsited);
    small.broken("then: pack the_second_hour plays on no map, and this pack's site is on wend");

    // A pack seated by role stands nobody in its first scene's file: the copy as it is.
    let small = Small::new("then-four");
    small.second_hour(|_| {});
    small.broken(
        "then: the first scene of the_second_hour (p1_quay) stands no bren, torva, kit, ilsa",
    );
}

impl Small {
    /// Makes `the_second_hour` beside the pack, a copy of it with `change` made to its
    /// skeleton, and names it as the pack's `then`.
    fn second_hour(&self, change: impl Fn(&mut Value)) {
        self.load();
        let copy = self.root.join("scenarios/the_second_hour");
        for entry in walk(&self.pack()) {
            let to = copy.join(entry.strip_prefix(self.pack()).expect("inside"));
            std::fs::create_dir_all(to.parent().expect("a folder")).expect("the folder");
            std::fs::copy(&entry, &to).expect("copied");
        }
        let file = copy.join("adventure.json");
        let mut second: Value = read_json(&file).expect("the copy's skeleton");
        second["id"] = json!("the_second_hour");
        second.as_object_mut().expect("the skeleton").remove("then");
        change(&mut second);
        std::fs::write(&file, second.to_string()).expect("written");
        self.skeleton(|s| s["then"] = json!("the_second_hour"));
    }
}

fn walk(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("a folder").flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(walk(&path));
        } else {
            out.push(path);
        }
    }
    out
}

/// H5: the lowest endings fall short of level 2, and so does an ending that closes the pack.
#[test]
fn both_ways_to_the_next_pack_give_level_two() {
    let small = Small::new("h5-lowest");
    small.edit("scenes/p3_yard.md", |t| t.replace("xp: 200", "xp: 150"));
    small.broken("then: the scenes' lowest endings give 250 XP");

    let small = Small::new("h5-closes");
    small.edit("scenes/p3_yard.md", |t| t.replace("xp: 250", "xp: 199"));
    small.broken(
        "scenes/p3_yard.md closes with yard_lost at 299 XP (100 from the scenes before it and its own 199)",
    );
}

/// S5: a companion whose build names no class.
#[test]
fn the_cast_finds_every_companions_class() {
    let small = Small::new("s5");
    let file = small.characters().join("ilsa/build.json");
    let mut build: Value = read_json(&file).expect("the build");
    build.as_object_mut().expect("the build").remove("class");
    std::fs::write(&file, build.to_string()).expect("written");
    small.broken("characters/ilsa/build.json has no class");
    let (id, class) =
        companion_build(&crate::pack::studio().join("characters"), "kit").expect("Kit's build");
    assert_eq!((id.as_str(), class.as_str()), ("paladin_l2", "paladin"));
}

/// S7: a note missing, a heading that is neither part, a note twice, one for the card's own
/// route and one for a stranger.
#[test]
fn every_card_has_two_notes_a_route() {
    let small = Small::new("s7-missing");
    small.card("bren", |t| {
        let at = t.find("## Route ilsa: after").expect("the note");
        t[..at].to_string()
    });
    small.broken("characters/bren/character.md has no `## Route ilsa: after` note");

    let small = Small::new("s7-heading");
    small.card("ilsa", |t| {
        t.replace("## Route kit: after", "## Route kit: later")
    });
    small.broken("characters/ilsa/character.md: `## Route kit: later`: a route's note is headed");

    let small = Small::new("s7-twice");
    small.card("torva", |t| format!("{t}\n## Route kit: after\n\nAgain.\n"));
    small.broken("characters/torva/character.md: `## Route kit: after` is there twice");

    let small = Small::new("s7-own");
    small.card("kit", |t| {
        format!("{t}\n## Route kit: after\n\nMine.\n\n## Route maren: after\n\nHers.\n")
    });
    small.broken("characters/kit/character.md has a note for the route where kit left");
    small.broken("characters/kit/character.md has a note for the route maren, who is no companion");
}

/// S8: the paper in the reader's note differs from the scene's by a word.
#[test]
fn a_paper_read_aloud_is_the_scenes_text() {
    let small = Small::new("s8");
    small.card("kit", |t| {
        t.replace("Equal shares.", "Equal shares, more or less.")
    });
    let found = small.broken("the paper it sets off is in no scene of this pack word for word");
    assert_eq!(
        found.len(),
        3,
        "once for each route Kit has a note for: {found:#?}"
    );
    assert_eq!(
        set_off(&format!("Before.\n\n{PAPER}\n\nAfter.\n> One more.\n")),
        [
            "“We, the Undersigned, take the hand who marks below into our company. Equal shares.”",
            "One more."
        ]
    );
}

/// A card's route notes are no part of the card a player is given at a table with no made
/// hero, and a card with none is the card as written.
#[test]
fn a_players_card_has_no_route_notes() {
    let small = Small::new("card");
    let text = std::fs::read_to_string(small.characters().join("kit/character.md")).expect("it");
    let card = crate::pack::characters::card_of(&text);
    assert!(!card.contains("## Route"), "{card}");
    assert!(!card.contains("left this autumn"), "{card}");
    assert!(card.contains("## What I play for"), "{card}");
    let notes = route_notes(&crate::pack::characters::card_of_whole(&text)).expect("the notes");
    assert_eq!(notes.keys().collect::<Vec<_>>(), ["bren", "torva", "ilsa"]);
    assert!(
        notes["bren"]
            .until_the_green
            .as_deref()
            .is_some_and(|n| n.contains("Equal shares"))
    );
    assert_eq!(
        notes["bren"].after.as_deref(),
        Some("The new hand has bren's place.")
    );

    // The card the writers keep holds the notes of the pack that is played, and a player's
    // prompt at a table with no made hero none of them.
    let studio = crate::pack::studio().join("characters/kit/character.md");
    let written = std::fs::read_to_string(studio).expect("Kit's card");
    let given = crate::pack::characters::card_of(&written);
    assert!(!given.contains("## Route"), "{given}");
    assert!(given.contains("## What I play for"), "{given}");
    let plain = "---\nname: A\n---\n\n# A\n\n## What I play for\n\nBody.\n";
    assert_eq!(
        crate::pack::characters::card_of(plain),
        "# A\n\n## What I play for\n\nBody.\n"
    );
}

/// S7: at a table with a made hero a player's prompt holds the notes of this run's route and
/// no other: both in the prologue, only *after* anywhere else, and none on the card's own route.
#[test]
fn a_prompt_holds_the_notes_of_its_own_route() {
    let small = Small::new("route-notes");
    let text = std::fs::read_to_string(small.characters().join("kit/character.md")).expect("it");
    let whole = crate::pack::characters::card_of_whole(&text);
    let plain = crate::pack::characters::card_of(&text);

    let prologue = card_on_route(&whole, "bren", true).expect("the card");
    let told = format!(
        "{plain}\n{ROUTE_IN_PROMPT}\n\nbren left this autumn.\n\n{PAPER}\n\nThe new hand has bren's place.\n"
    );
    assert_eq!(prologue, told);

    let mill = card_on_route(&whole, "bren", false).expect("the card");
    let told = format!("{plain}\n{ROUTE_IN_PROMPT}\n\nThe new hand has bren's place.\n");
    assert_eq!(mill, told);

    // Kit is the one who left on Kit's own route, and no card of Kit's is played there.
    assert_eq!(card_on_route(&whole, "kit", true).expect("the card"), plain);
    // A card with no notes, a made hero's, is the card as written.
    assert_eq!(
        card_on_route(&plain, "bren", true).expect("the card"),
        plain
    );
}

/// S9: the Narrator's line says who left, the hero's trade and who each header's role is, by
/// the names on the cards.
#[test]
fn the_narrator_is_told_the_route() {
    let small = Small::new("route-line");
    let dir = small.pack();
    let (adventure, scenes) = (
        read_skeleton(&dir).expect("the skeleton"),
        read_text_scenes(&dir).expect("the scenes"),
    );
    let line = |trade: &str| {
        let seating = Seating::of(&adventure, &scenes, trade, "hero_l1", &small.characters());
        let seating = seating.expect("the builds").expect("seated by role");
        assert_eq!(seating.owner.as_deref(), Some("show_owner"));
        seating.route_line_in("Ann", &small.characters())
    };
    assert_eq!(
        line("wizard"),
        "The company on this route, set by the table: Ilsa is the one who left, and the hero Ann is a wizard in that seat. The headers' `saltmouth` is Kit; `halfway` is Bren and Torva. Where a scene speaks of the one who left, of the missing trade or of the hero's own trade, it means these: never work the route out from the prose."
    );
    let cleric = line("cleric");
    assert!(
        cleric.contains("Kit is the one who left, and the hero Ann is a cleric in that seat."),
        "{cleric}"
    );
    assert!(cleric.contains("`saltmouth` is Bren;"), "{cleric}");
}

/// The engine's refusal on a route is named with who left: Kit's build is one the engine does
/// not have, and on the route where Bren left Kit joins at the gate.
#[test]
fn a_route_the_engine_refuses_is_named() {
    let small = Small::new("route");
    let file = small.characters().join("kit/build.json");
    let mut build: Value = read_json(&file).expect("the build");
    build["id"] = json!("no_such_build");
    std::fs::write(&file, build.to_string()).expect("written");
    let found = small.broken("the engine refused scene");
    assert!(
        found[0].starts_with("the engine refused scene p2_gate on the route where bren left"),
        "{found:#?}"
    );
    // On the route where Kit left nobody joins as Kit, so three routes are refused.
    assert_eq!(found.len(), 3, "{found:#?}");
}
