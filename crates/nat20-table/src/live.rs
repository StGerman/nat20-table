//! A live game of an adventure (CON-54, design §7.4): the pack read whole, its engine, the model
//! Narrator and model AI players, and the human's seat, played to its end on the table loop. What
//! `npm run play:full` does in TS, less what the Rust table leaves out: Russian seat names, the
//! people book, pictures, the chapter page and the map, the move suggestions and the person card's
//! look, Langfuse tracing and the run record's build and settings.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, PoisonError};
use std::time::Duration;

use nat20_api_contract::Handle;
use nat20_seat_contract::Language;
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::agents::dm::{ModelDm, ModelDmConfig};
use crate::agents::player::{Human, ModelPlayer, ModelPlayerConfig, OpenSession, card_name};
use crate::agents::{DmAgent, PlayerAgent, Seat};
use crate::engine::GameEngine;
use crate::guards;
use crate::pack::adventure::{Adventure, SeatKind, russian_names};
use crate::pack::read::{PackText, read_pack};
use crate::pack::text_scene;
use crate::prompts::Prompts;
use crate::responses::{SessionHandle, SharedTransport};
use crate::seat::SeatHandle;
use crate::seat_lines::{PeopleBook, SeatNames};
use crate::state::{GameState, StopKind, TableOptions, write_out};
use crate::table_loop::{LoopOptions, RunReport, TableLoop};
use crate::tools::TextSceneTerms;

/// The model and effort each seat plays on (TS `settings.ts` defaults).
pub const MODEL: &str = "gpt-6.1-terra";

/// How a live game is played: TS `play:full`'s defaults.
#[derive(Debug, Clone)]
pub struct LiveOptions {
    /// The run's language.
    pub language: Language,
    /// The Narrator's model and effort.
    pub dm: (String, String),
    /// The AI players' model and effort.
    pub players: (String, String),
    /// The run stops after this long from its start; none when zero.
    pub time_limit: Duration,
    /// Quiet explore rounds before the run stops as stalled; none when zero.
    pub stall_rounds: u32,
    /// Decisions before the run stops.
    pub max_steps: u64,
    /// The engine's seed; a fresh one when absent.
    pub seed: Option<u32>,
}

impl Default for LiveOptions {
    fn default() -> Self {
        LiveOptions {
            language: Language::En,
            dm: (MODEL.into(), "medium".into()),
            players: (MODEL.into(), "low".into()),
            time_limit: Duration::from_secs(120 * 60),
            stall_rounds: 12,
            max_steps: 50_000,
            seed: None,
        }
    }
}

/// An adventure read and cast, before anything starts: what the server checks a new table by.
pub struct Cast {
    /// The pack's folder.
    pub dir: PathBuf,
    /// The pack read whole.
    pub pack: PackText,
    /// The human's character; none at an all-AI table.
    pub human: Option<Handle>,
    /// The AI players, in the pack's order, each with its card and class.
    pub ai: Vec<(Handle, String, String)>,
    /// What the table calls each party member: its handle, its card's name, the pack's names.
    pub names: HashMap<Handle, Vec<String>>,
    /// The prompts.
    pub prompts: Prompts,
}

impl Cast {
    /// The adventure's title in the run's language.
    pub fn title(&self, language: Language) -> String {
        let a = &self.pack.adventure;
        match language {
            Language::Ru => a.title_ru.clone().unwrap_or_else(|| a.title.clone()),
            _ => a.title.clone(),
        }
    }

    /// How the seat names each party member: the name on its card.
    pub fn seat_names(&self) -> BTreeMap<String, String> {
        self.names
            .iter()
            .map(|(h, names)| (h.0.clone(), names.get(1).unwrap_or(&h.0).clone()))
            .collect()
    }
}

/// Reads `scenarios/<adventure>` of `repo` and casts its party (TS `castParty`): the human on the
/// pack's human seat when `seated`, every other member an AI player with its card and its class
/// from its pregen in the first scene.
pub fn cast(repo: &Path, adventure: &str, seated: bool) -> Result<Cast, String> {
    if adventure.is_empty()
        || !adventure
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-')
    {
        return Err(format!(
            "{adventure:?} is not an adventure's name: lowercase letters, digits, `_` and `-`."
        ));
    }
    let dir = repo.join("scenarios").join(adventure);
    if !dir.is_dir() {
        return Err(format!(
            "No adventure {adventure} in the server's checkout (`scenarios/`)."
        ));
    }
    // A living-world pack (its campaign, road and journey) is not played on the Rust table yet.
    if crate::pack::read::skeleton_file(&dir).ends_with("campaign.json") {
        return Err(format!(
            "{adventure} is a living-world campaign, which the Rust table does not play yet."
        ));
    }
    let pack = read_pack(&dir)?;
    let adv = &pack.adventure;
    let card_of = |card: &Option<String>| -> Result<String, String> {
        card.as_ref().map_or(Ok(String::new()), |c| {
            std::fs::read_to_string(dir.join(c)).map_err(|e| format!("{c}: {e}"))
        })
    };
    let human = if seated {
        let h = adv
            .party
            .iter()
            .find(|p| p.seat == SeatKind::Human)
            .ok_or_else(|| format!("{adventure}: the party has no human seat"))?;
        Some(Handle(h.handle.clone()))
    } else {
        None
    };
    let classes = classes(&dir, adv)?;
    let mut ai = Vec::new();
    let mut names = HashMap::new();
    for p in &adv.party {
        let card = card_of(&p.card)?;
        let mut all = vec![p.handle.clone()];
        for n in
            std::iter::once(card_name(&p.handle, &card)).chain(p.names.clone().unwrap_or_default())
        {
            if !all.contains(&n) {
                all.push(n);
            }
        }
        names.insert(Handle(p.handle.clone()), all);
        if human.as_ref().is_some_and(|h| h.0 == p.handle) {
            continue;
        }
        if p.card.is_none() {
            return Err(format!(
                "{adventure}: party {} has an AI seat and no card",
                p.handle
            ));
        }
        let class = classes.get(&p.handle).cloned().ok_or_else(|| {
            format!("{adventure}: party {} has an AI seat and no pregen in the first scene, so no class", p.handle)
        })?;
        ai.push((Handle(p.handle.clone()), card, class));
    }
    let prompts = Prompts::from_files(&repo.join("game/prompts"))?;
    Ok(Cast {
        dir,
        pack,
        human,
        ai,
        names,
        prompts,
    })
}

/// Each party member's class from its pregen in the pack's first scene (`nat20_core::class.fighter`
/// is `fighter`).
fn classes(dir: &Path, adv: &Adventure) -> Result<HashMap<String, String>, String> {
    let Some(first) = adv.scenes.first() else {
        return Err("the adventure has no scene".into());
    };
    let file = dir.join("scenes").join(format!("{}.json", first.id));
    let scene: Value = std::fs::read_to_string(&file)
        .map_err(|e| format!("{}: {e}", file.display()))
        .and_then(|t| serde_json::from_str(&t).map_err(|e| format!("{}: {e}", file.display())))?;
    // Where the engine reads them, so the cast and the sheets agree.
    let pregens = nat20_api_server::paths::pregens_dir();
    let mut out = HashMap::new();
    for p in &adv.party {
        let pregen = scene["creatures"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|c| c["handle"] == json!(p.handle))
            .and_then(|c| c["pregen"].as_str());
        let Some(pregen) = pregen else { continue };
        let file = pregens.join(format!("{pregen}.json"));
        let sheet: Value = std::fs::read_to_string(&file)
            .map_err(|e| format!("{}: {e}", file.display()))
            .and_then(|t| {
                serde_json::from_str(&t).map_err(|e| format!("{}: {e}", file.display()))
            })?;
        if let Some(class) = sheet["class"].as_str() {
            out.insert(
                p.handle.clone(),
                class.rsplit('.').next().unwrap_or(class).to_string(),
            );
        }
    }
    Ok(out)
}

/// Plays `cast` to its end with the run's files in `run_dir`, its model calls through `transport`
/// and the human at `seat` (none at an all-AI table). `stop` ends the run as an operator stop at
/// its next decision; the run folder is written either way.
pub async fn play(
    cast: Cast,
    options: LiveOptions,
    run_dir: &Path,
    transport: SharedTransport,
    seat: Option<SeatHandle>,
    stop: CancellationToken,
) -> Result<RunReport, String> {
    std::fs::create_dir_all(run_dir).map_err(|e| format!("{}: {e}", run_dir.display()))?;
    let language = options.language;
    let russian = language == Language::Ru;
    let adventure = &cast.pack.adventure;
    // The pack's site keeps its deeds (ENG-44): a person killed in one scene stays dead later.
    let site = adventure
        .site
        .as_ref()
        .map(serde_json::to_value)
        .transpose()
        .map_err(|e| e.to_string())?;
    let engine = Arc::new(GameEngine::start_at_site("table", &cast.dir, options.seed, site).await?);
    let ai: Vec<Handle> = cast.ai.iter().map(|(h, _, _)| h.clone()).collect();
    let mut table = TableOptions::new(engine.clone(), cast.human.clone(), ai.clone());
    table.seated = seat.is_some();
    table.record_inputs = true;
    table.names = Some(SeatNames::new(language, Vec::new(), PeopleBook::default()));
    let ids = guards::pack_ids(&cast.dir)?;
    let rolls = engine.clone();
    table.speech_guard = Some(guards::speech_guard(
        ids.shown.clone(),
        russian,
        Some(ids.dm_only.clone()),
    ));
    table.narration_guard = Some(guards::narration_guard(
        ids,
        move |id| {
            rolls
                .rolls
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .contains(id)
        },
        russian,
    ));
    let (game, emits) = GameState::new(table);
    let asking = seat.clone();
    let seat: Option<Arc<dyn Seat>> = seat.map(|s| Arc::new(s) as Arc<dyn Seat>);
    let writer = tokio::spawn(write_out(
        emits,
        Some(run_dir.join("transcript.jsonl")),
        Some(run_dir.join("inputs.jsonl")),
        seat.clone(),
    ));
    let open: OpenSession =
        Arc::new(move |config, tools| SessionHandle::open(config, transport.clone(), tools));
    let human_name = cast.human.clone();
    let mut players: Vec<Arc<dyn PlayerAgent>> = Vec::new();
    let russian_names = if russian {
        // The players know only the places the party knows; the whole list is the Narrator's.
        russian_names(adventure, false)
            .into_iter()
            .chain(crate::pack::campaign::known_place_names(&cast.dir)?)
            .collect()
    } else {
        Vec::new()
    };
    for (handle, card, class) in &cast.ai {
        let mut config = ModelPlayerConfig::new(
            &handle.0,
            card,
            class,
            &options.players.0,
            &options.players.1,
        );
        config.language = language;
        config.human = human_name.clone().map_or(Human::None, Human::Named);
        config.russian_names.clone_from(&russian_names);
        config.open = Some(open.clone());
        players.push(Arc::new(ModelPlayer::new(config, &cast.prompts)?));
    }
    let ai_names: Vec<String> = ai.iter().map(|h| h.0.clone()).collect();
    let mut config = ModelDmConfig::new(
        human_name.as_ref().map(|h| h.0.as_str()),
        &ai_names,
        &options.dm.0,
        &options.dm.1,
    );
    config.language = language;
    config.open = Some(open);
    if let Some(seat) = seat.clone() {
        // One task forwards the previews in order, so a clear never overtakes the text before it.
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<Option<String>>();
        tokio::spawn(async move {
            while let Some(text) = rx.recv().await {
                seat.preview(text).await;
            }
        });
        config.preview = Some(Arc::new(move |text| {
            let _ = tx.send(text);
        }));
    }
    let dm: Arc<dyn DmAgent> = Arc::new(ModelDm::new(config, &cast.pack, &cast.prompts)?);
    let mut lo = LoopOptions::new(game, dm, players, seat);
    let scenes = &adventure.scenes;
    lo.finale = scenes.last().map(|s| s.id.clone());
    lo.rests = scenes
        .iter()
        .filter(|s| s.rest.is_some())
        .map(|s| s.id.clone())
        .collect::<HashSet<_>>();
    lo.stat_blocks = adventure.stat_blocks.clone();
    lo.text_scenes = text_scene::terms(&cast.pack.text_scenes, &adventure.npcs, russian)
        .into_iter()
        .map(|(id, t)| {
            let terms = TextSceneTerms {
                here: t.here,
                later: t.later,
                on_end: t
                    .on_end
                    .iter()
                    .map(|r| serde_json::to_value(r).unwrap_or(Value::Null))
                    .collect(),
                names: t.names.into_iter().collect(),
            };
            (id, terms)
        })
        .collect();
    lo.situation = lo.seat.is_some();
    lo.names = cast.names.clone();
    lo.max_steps = options.max_steps;
    lo.stall_rounds = options.stall_rounds;
    lo.run_dir = Some(run_dir.to_path_buf());
    let table = TableLoop::new(lo);
    let first = scenes
        .first()
        .map(|s| s.id.clone())
        .ok_or("the adventure has no scene")?;
    // The time limit and an operator stop end the run at its next decision; a wake in flight
    // finishes or times out first.
    let watcher = tokio::spawn({
        let table = table.clone();
        let limit = options.time_limit;
        async move {
            let time_up = async {
                if limit.is_zero() {
                    std::future::pending::<()>().await;
                }
                tokio::time::sleep(limit).await;
            };
            tokio::select! {
                () = stop.cancelled() => table.end("the table was stopped", Some(StopKind::Operator)),
                () = time_up => {
                    let minutes = limit.as_secs() / 60;
                    table.end(&format!("the {minutes}-minute time limit"), Some(StopKind::TimeLimit));
                    // An open ask ends now, as TS's `stopAsking` ends it: nobody need answer it
                    // for the run to stop.
                    if let Some(seat) = asking {
                        let why = crate::words::Ui(language).time_limit(i64::try_from(minutes).unwrap_or(i64::MAX));
                        seat.stop_asking(Some(why)).await;
                    }
                }
            }
        }
    });
    let report = table.run(&first, None).await;
    watcher.abort();
    drop(table);
    let written = tokio::time::timeout(Duration::from_secs(10), writer)
        .await
        .map_err(|_| "the writer did not end after the run".to_string())
        .and_then(|joined| joined.map_err(|e| e.to_string()))
        .and_then(|written| written);
    let report = report?;
    written?;
    std::fs::write(
        run_dir.join("report.json"),
        serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("could not write the report: {e}"))?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::CallItem;
    use crate::responses::{FakeTransport, ScriptedAnswer};

    fn repo() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
    }

    /// The Mill casts as its pack seats it: Bren the human's, the others AI players with a card
    /// and a class; with no human, Bren is an AI player too. A bad name never reaches the disk.
    #[test]
    fn the_mill_casts() {
        let seated = cast(&repo(), "the_silent_mill", true).expect("the cast");
        assert_eq!(seated.human, Some(Handle("bren".into())));
        assert!(
            seated
                .ai
                .iter()
                .all(|(h, card, class)| h.0 != "bren" && !card.is_empty() && !class.is_empty())
        );
        assert_eq!(seated.title(Language::En), "The Silent Mill");
        let all = cast(&repo(), "the_silent_mill", false).expect("the cast");
        assert_eq!(all.human, None);
        assert_eq!(all.ai.len(), seated.ai.len() + 1);
        assert_eq!(
            all.ai
                .iter()
                .find(|(h, _, _)| h.0 == "bren")
                .map(|(_, _, c)| c.as_str()),
            Some("fighter")
        );
        let campaign = cast(&repo(), "fair_in_wend", true)
            .err()
            .unwrap_or_default();
        assert!(campaign.contains("living-world"), "{campaign}");
        for bad in ["", "../worlds", "The_Mill", "a/b"] {
            assert!(cast(&repo(), bad, true).is_err(), "{bad:?}");
        }
    }

    /// An all-AI Mill on a model that only ever answers in words: the run starts, posts the
    /// Narrator's prompt with the pack in it, stops on its step limit and writes its folder.
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    async fn an_all_ai_game_plays_and_writes_its_folder() {
        let dir = std::env::temp_dir().join(format!("nat20-live-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let item = json!({"type": "message", "role": "assistant", "content": [{"type": "output_text", "text": "The green is quiet."}]});
        let fake = Arc::new(FakeTransport::new(move |_, _| ScriptedAnswer {
            events: vec![CallItem::Data(
                json!({"type": "response.completed", "response": {"output": [item.clone()]}})
                    .to_string(),
            )],
            end: None,
        }));
        let cast = cast(&repo(), "the_silent_mill", false).expect("the cast");
        let pack_text = cast.pack.text.clone();
        let options = LiveOptions {
            max_steps: 3,
            time_limit: Duration::ZERO,
            seed: Some(1),
            ..LiveOptions::default()
        };
        let report = tokio::time::timeout(
            Duration::from_secs(120),
            play(
                cast,
                options,
                &dir,
                fake.clone(),
                None,
                CancellationToken::new(),
            ),
        )
        .await
        .expect("the run ends")
        .expect("the run");
        assert_eq!(report.stop, Some(StopKind::Stalled), "{}", report.ended);
        for file in [
            "transcript.jsonl",
            "inputs.jsonl",
            "session-log.jsonl",
            "report.json",
        ] {
            assert!(dir.join(file).is_file(), "{file}");
        }
        let bodies = fake.bodies();
        assert!(
            bodies.iter().any(|b| b["instructions"]
                .as_str()
                .is_some_and(|i| i.ends_with(pack_text.as_str()))),
            "the Narrator's prompt closes with the pack"
        );
        assert!(bodies.iter().all(|b| b["model"] == MODEL));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
