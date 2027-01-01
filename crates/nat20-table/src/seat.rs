//! The seat actor (TS `game/src/seat-wire/web-seat.ts` and `seat-log.ts`): one task per table that
//! owns the human's seat: the window connected now, every event and ask it was sent, and the ask
//! open. A game drives it through [`SeatHandle`], the table's `Seat`; the server hands it each
//! window's socket. Nothing else touches its state.
//!
//! A window with the token replaces the one before it, which is closed with `CLOSE_REPLACED`. A
//! window that drops comes back with `resume` and is sent what it missed (the log below). The
//! table never waits for a window: what it shows while none is here is kept for the next.

use std::{
    collections::{BTreeMap, HashMap, VecDeque},
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
};

use nat20_seat_contract::{
    CLOSE_REPLACED, HostMessage, HumanPrompt, Language, NarratorVoice, PageCommand, PageMessage,
    PlayerIntent, PlayersEffort, SeatCommand, SuggestState, SuggestionsMet, TableEvent,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::{mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;

use crate::art::ArtGate;
use crate::save::Save;
use crate::words;
use nat20_runtime::{Outbox, Outgoing, wires};

/// The largest frame a window may send: a bigger one drops the window, not the table.
pub const MAX_FRAME: usize = 64 * 1024;

/// The longest text intent, in UTF-16 units.
pub const MAX_TEXT: usize = 2000;
/// The longest name of a model a window may choose.
const MAX_MODEL: usize = 64;

/// The seat's run: what it says in `hello`, and where it writes what it sent.
#[derive(Debug, Clone)]
pub struct SeatConfig {
    /// The run's id.
    pub run: String,
    /// The run's language.
    pub language: Language,
    /// The human's character's handle.
    pub handle: String,
    /// The adventure's title in the run's language.
    pub title: String,
    /// How the seat names each party character, when known.
    pub names: Option<BTreeMap<String, String>>,
    /// The run folder's `seat-wire.jsonl` (TS `SEAT_WIRE_JSONL`): every event as `{seq, seat, event}`
    /// and every message the table says as `{seat, message}`, written before it is sent, so the audit
    /// reads all the table told the window and a run's tape replays. Not `hello`, a `refused`, or a
    /// resume's sending again, as in TS. `None` writes nothing. Written unbuffered, a line at a time,
    /// as TS `appendFileSync` does: a crash loses no line already sent.
    pub tape: Option<PathBuf>,
}

/// The run folder's tape of the seat wire.
pub const SEAT_WIRE_JSONL: &str = "seat-wire.jsonl";

/// Whether a window is at the seat now, and whether one ever sat.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SeatStatus {
    /// A window is connected now.
    pub seated: bool,
    /// A window has connected at least once.
    pub ever_seated: bool,
    /// The name of the place the page is at, once it was told one.
    pub place: Option<String>,
}

/// The run folder's answers, each as it arrived: `{ask, intent}`. A story that closed before the
/// table was done with one opens with it (saves design §3).
pub const ANSWERS_JSONL: &str = "answers.jsonl";

enum SeatMsg {
    Connect {
        conn: u64,
        out: Outbox,
    },
    Frame {
        conn: u64,
        text: String,
    },
    Gone {
        conn: u64,
    },
    Show(TableEvent),
    Ask {
        id: String,
        prompt: HumanPrompt,
        reply: oneshot::Sender<Answer>,
    },
    Busy(Waits),
    Preview(Option<String>),
    Unnarrated,
    Answering(bool),
    Suggest {
        state: SuggestState,
        rows: Option<Vec<String>>,
    },
    Status(oneshot::Sender<SeatStatus>),
    Settled(oneshot::Sender<Vec<Unplayed>>),
    WhenSeated(oneshot::Sender<()>),
    WhenPageSent(oneshot::Sender<()>),
    StopAsking(Option<String>),
}

/// Who the table waits on, as [`HostMessage::Busy`] says it; the default is nobody.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Waits {
    /// The line to show.
    pub on: Option<String>,
    /// Everyone thinking now: companions' handles, `dm` for the Narrator.
    pub who: Vec<String>,
    /// The one whose words or deed the story is waiting for.
    pub lands: Option<String>,
}

impl Waits {
    /// Only a line, with nobody named.
    pub fn line(on: Option<String>) -> Self {
        Waits {
            on,
            ..Waits::default()
        }
    }

    fn message(self) -> HostMessage {
        let Waits { on, who, lands } = self;
        HostMessage::Busy { on, who, lands }
    }
}

/// How the window last asked the agents to think (CON-142): each field the table's own choice when
/// absent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Minds {
    /// The Narrator's model.
    pub narrator_model: Option<String>,
    /// How hard the AI players think.
    pub players_effort: Option<PlayersEffort>,
}

/// The handle to a table's seat actor: the `Seat` a game shows to and asks, and the door the
/// server hands windows through. Cheap to clone. Every call returns once the actor has the
/// message; an actor that is gone (the table stopped) takes nothing and answers `quit`.
#[derive(Clone)]
pub struct SeatHandle {
    tx: mpsc::Sender<SeatMsg>,
    gate: ArtGate,
    voice: watch::Receiver<Option<NarratorVoice>>,
    minds: watch::Receiver<Minds>,
    idle: watch::Receiver<bool>,
    quit: CancellationToken,
    ended: CancellationToken,
    /// How many asks this seat was given; the last one's number.
    asks: Arc<AtomicU64>,
}

/// How an ask closed.
#[derive(Debug, Clone, PartialEq)]
pub struct Answer {
    /// What the human answered.
    pub intent: PlayerIntent,
    /// What became of the ask's suggestions, when the window said.
    pub suggestions: Option<SuggestionsMet>,
}

impl From<PlayerIntent> for Answer {
    fn from(intent: PlayerIntent) -> Self {
        Answer {
            intent,
            suggestions: None,
        }
    }
}

/// What a stopped seat answers every ask with.
fn quit() -> Answer {
    PlayerIntent::Command {
        name: SeatCommand::Quit,
    }
    .into()
}

impl SeatHandle {
    /// Starts the seat actor; it ends when `stop` is cancelled or every handle is dropped.
    pub fn spawn(config: SeatConfig, stop: CancellationToken) -> Self {
        Self::reopen(config, Past::default(), stop)
    }

    /// As [`SeatHandle::spawn`], at the seat of a story opened again: the window that comes is
    /// sent the page as it was. `config.run` must be another than before, or the window would
    /// think it has the page already, with the beat that was struck.
    pub fn reopen(config: SeatConfig, past: Past, stop: CancellationToken) -> Self {
        let (tx, rx) = mpsc::channel(256);
        let gate = ArtGate::default();
        let (chosen, voice) = watch::channel(None);
        let quit = CancellationToken::new();
        let ended = CancellationToken::new();
        let mut seat = Seat::new(config, gate.clone(), chosen, quit.clone());
        seat.ended = ended.clone();
        let asks = past.log.asks();
        past.log.events().for_each(|event| seat.gate.see(event));
        (seat.log, seat.unplayed) = (past.log, past.unplayed);
        let idle = seat.idle.subscribe();
        let minds = seat.minds.subscribe();
        tokio::spawn(seat.run(rx, stop));
        Self {
            tx,
            gate,
            voice,
            minds,
            idle,
            quit,
            ended,
            asks: Arc::new(AtomicU64::new(asks)),
        }
    }

    /// Whether the table is waiting on the human: an ask is open, or no window is at the seat.
    /// The run's time limit doesn't count that time (AGT-196).
    pub fn idle(&self) -> watch::Receiver<bool> {
        self.idle.clone()
    }

    /// The Narrator's voice the window last chose. `None` until the first window's `resume`, which
    /// settles on Plain when no choice came before it: the Narrator waits for that, or the first
    /// scene would be told before the phone has said which voice.
    pub fn voice(&self) -> watch::Receiver<Option<NarratorVoice>> {
        self.voice.clone()
    }

    /// How the window last asked the agents to think. A window says it before its voice, so it is
    /// known by the time the Narrator, who waits for the voice, opens its first session.
    pub fn minds(&self) -> watch::Receiver<Minds> {
        self.minds.clone()
    }

    /// Cancelled once this seat will ask nothing more: the window quit, the table stopped asking,
    /// or the seat ended. Whoever waits on the window (the Narrator, for its voice) stops on it.
    pub fn ended(&self) -> CancellationToken {
        self.ended.clone()
    }

    /// Ends when the window has quit, with or without an ask open: a table waiting on something
    /// other than the human (a model call held on the relay) stops on it.
    pub async fn quit_asked(&self) {
        self.quit.cancelled().await;
    }

    /// The art this seat's events have named, which `/art/` may serve it.
    pub fn gate(&self) -> &ArtGate {
        &self.gate
    }

    async fn send(&self, message: SeatMsg) {
        let _ = self.tx.send(message).await;
    }

    /// Shows the human one table event.
    pub async fn show(&self, event: TableEvent) {
        self.send(SeatMsg::Show(event)).await;
    }

    /// Asks the human and waits for the answer; `quit` once the window quit or the table stopped.
    pub async fn ask(&self, prompt: HumanPrompt) -> PlayerIntent {
        self.ask_open(prompt).await.wait().await
    }

    /// Asks the human without waiting, so the table can still send what goes with the ask
    /// (suggestions, who it waits on); [`Asked::wait`] takes the answer.
    pub async fn ask_open(&self, prompt: HumanPrompt) -> Asked {
        let (reply, answer) = oneshot::channel();
        let id = format!("a{}", self.asks.fetch_add(1, Ordering::SeqCst) + 1);
        self.send(SeatMsg::Ask {
            id: id.clone(),
            prompt,
            reply,
        })
        .await;
        Asked { id, answer }
    }

    /// The table stops asking (TS `stopAsking`): the open ask and every later one answer `quit`,
    /// and the window is told why, if a reason is given.
    pub async fn stop_asking(&self, why: Option<String>) {
        self.send(SeatMsg::StopAsking(why)).await;
    }

    /// Who the table waits on, or nothing named.
    pub async fn busy(&self, waits: Waits) {
        self.send(SeatMsg::Busy(waits)).await;
    }

    /// The narration as it is written, or cleared.
    pub async fn preview(&self, text: Option<String>) {
        self.send(SeatMsg::Preview(text)).await;
    }

    /// The narration of the lines shown failed.
    pub async fn unnarrated(&self) {
        self.send(SeatMsg::Unnarrated).await;
    }

    /// The table is answering a typed command, or is done.
    pub async fn answering(&self, on: bool) {
        self.send(SeatMsg::Answering(on)).await;
    }

    /// Suggestions for the open ask.
    pub async fn suggest(&self, state: SuggestState, rows: Option<Vec<String>>) {
        self.send(SeatMsg::Suggest { state, rows }).await;
    }

    /// Whether a window is here.
    pub async fn status(&self) -> SeatStatus {
        let (reply, answer) = oneshot::channel();
        self.send(SeatMsg::Status(reply)).await;
        answer.await.unwrap_or_default()
    }

    /// Returns once its tapes hold all it was sent before, with the answers of a struck beat it
    /// still holds.
    pub async fn settled(&self) -> Vec<Unplayed> {
        let (reply, answer) = oneshot::channel();
        self.send(SeatMsg::Settled(reply)).await;
        answer.await.unwrap_or_default()
    }

    /// Returns once a window has sat at the seat (at once if one has), or the seat is gone.
    pub async fn seated(&self) {
        let (reply, answer) = oneshot::channel();
        self.send(SeatMsg::WhenSeated(reply)).await;
        let _ = answer.await;
    }

    /// Returns once a window was sent its page, and not only the `hello`; false when the seat is
    /// gone before that.
    pub async fn page_sent(&self) -> bool {
        let (reply, answer) = oneshot::channel();
        self.send(SeatMsg::WhenPageSent(reply)).await;
        answer.await.is_ok()
    }

    /// A window's socket arrived: `out` is where the actor writes to it. Called by the server.
    pub async fn connect(&self, conn: u64, out: Outbox) {
        self.send(SeatMsg::Connect { conn, out }).await;
    }

    /// A text frame from that window.
    pub async fn frame(&self, conn: u64, text: String) {
        self.send(SeatMsg::Frame { conn, text }).await;
    }

    /// That window's socket closed.
    pub async fn gone(&self, conn: u64) {
        self.send(SeatMsg::Gone { conn }).await;
    }
}

/// An ask the human has not answered yet.
pub struct Asked {
    id: String,
    answer: oneshot::Receiver<Answer>,
}

impl Asked {
    /// The ask's id on the wire.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// The human's answer; `quit` once the window quit or the table stopped.
    pub async fn wait(self) -> PlayerIntent {
        self.answer().await.intent
    }

    /// The answer with what the window said of the ask's suggestions.
    pub async fn answer(self) -> Answer {
        self.answer.await.unwrap_or_else(|_| quit())
    }
}

struct OpenAsk {
    id: String,
    reply: oneshot::Sender<Answer>,
}

/// One line of `seat-wire.jsonl`, in the TS table's key order.
#[derive(Serialize)]
#[serde(untagged)]
enum TapeLine<'a> {
    Event {
        seq: u64,
        seat: &'a str,
        event: &'a TableEvent,
    },
    Message {
        seat: &'a str,
        message: &'a HostMessage,
    },
}

/// A line of `seat-wire.jsonl` as it is read back.
#[derive(Deserialize)]
#[serde(untagged)]
enum TapeRead {
    Event { event: TableEvent },
    Message { message: HostMessage },
}

/// A line of `answers.jsonl`.
#[derive(Serialize, Deserialize)]
struct Given {
    ask: String,
    intent: PlayerIntent,
}

/// An answer the player gave in the beat that was struck, with the question it was to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Unplayed {
    prompt: HumanPrompt,
    /// The list the window showed.
    list: Option<TableEvent>,
    /// What the page told since the question before it, or since the save: what was asked, in the
    /// Narrator's words.
    told: Vec<TableEvent>,
    intent: PlayerIntent,
}

/// What the seat of a story opened again starts with.
#[derive(Debug, Default)]
pub struct Past {
    log: SeatLog,
    unplayed: VecDeque<Unplayed>,
    lost: bool,
}

impl Past {
    /// The seat as `save` in `dir` left it, and the answers the player gave after it.
    pub fn read(dir: &Path, save: &Save) -> Result<Past, String> {
        let (told, struck) = save.halves(dir, SEAT_WIRE_JSONL)?;
        let (_, given) = save.halves(dir, ANSWERS_JSONL)?;
        let mut log = SeatLog::default();
        log.read(&told)?;
        let mut after = SeatLog::default();
        after.read(&struck)?;
        let mut list = log.list().cloned();
        let mut asked = HashMap::new();
        let mut told = Vec::new();
        let lost = after.entries.iter().any(Entry::is_told);
        for entry in after.entries {
            match entry {
                Entry::Event { event, .. } => {
                    if matches!(event, TableEvent::Options { .. }) {
                        list = Some(event.clone());
                    }
                    if !is_lost_line(&event) {
                        told.push(event);
                    }
                }
                Entry::Placed {
                    message: HostMessage::Ask { id, prompt },
                    ..
                } => {
                    asked.insert(id, (prompt, list.clone(), std::mem::take(&mut told)));
                }
                _ => {}
            }
        }
        let mut unplayed = VecDeque::new();
        for line in given.lines() {
            let given: Given =
                serde_json::from_str(line).map_err(|e| format!("{ANSWERS_JSONL}: {e}"))?;
            // One who left by the menu comes back to play.
            if given.intent == quit().intent {
                break;
            }
            let Some((prompt, list, told)) = asked.remove(&given.ask) else {
                break;
            };
            unplayed.push_back(Unplayed {
                prompt,
                list,
                told,
                intent: given.intent,
            });
        }
        // An opening that got no further than this one's answers, or only through some of them,
        // still has the rest in the save; one that went another way has its own.
        if save.unplayed.starts_with(unplayed.make_contiguous()) {
            unplayed = save.unplayed.clone().into();
        }
        // Whatever stood on the screen then belongs to the process that is gone.
        let log = SeatLog {
            entries: log.entries,
            events: log.events,
            ..SeatLog::default()
        };
        Ok(Past {
            log,
            unplayed,
            lost,
        })
    }

    /// Whether the player read something of the beat that was struck. Their own words are not
    /// counted: the story takes them again.
    pub(crate) fn lost(&self) -> bool {
        self.lost
    }

    /// The answers alone, for a save.
    pub(crate) fn unplayed(self) -> Vec<Unplayed> {
        self.unplayed.into()
    }
}

/// The run's `seat-wire.jsonl`.
enum Tape {
    Unopened(PathBuf),
    Open(File),
}

/// The actor's state.
struct Seat {
    config: SeatConfig,
    log: SeatLog,
    gate: ArtGate,
    voice: watch::Sender<Option<NarratorVoice>>,
    minds: watch::Sender<Minds>,
    /// See [`SeatHandle::idle`]; nobody has come yet, so it starts true.
    idle: watch::Sender<bool>,
    /// `seat-wire.jsonl`, opened at the first line; `None` once it failed, said once.
    tape: Option<Tape>,
    /// `answers.jsonl`, beside it.
    answers: Option<Tape>,
    /// The struck beat's answers not taken yet; the first question that is not theirs drops them.
    unplayed: VecDeque<Unplayed>,
    /// What the page told since the last question, while there are such answers.
    told: Vec<TableEvent>,
    client: Option<(u64, Outbox)>,
    /// The window at the seat already resumed: one resume per connection, so a window that
    /// repeats it cannot queue the log again and again.
    resumed: bool,
    ever_seated: bool,
    /// The name of the place the page is at.
    place: Option<String>,
    waiting_for_seat: Vec<oneshot::Sender<()>>,
    /// Told at the first `resume`.
    waiting_for_page: Vec<oneshot::Sender<()>>,
    open: Option<OpenAsk>,
    quitting: bool,
    /// Cancelled when the window quits.
    quit: CancellationToken,
    /// Cancelled once the seat will ask nothing more.
    ended: CancellationToken,
}

impl Seat {
    fn new(
        config: SeatConfig,
        gate: ArtGate,
        voice: watch::Sender<Option<NarratorVoice>>,
        quit: CancellationToken,
    ) -> Self {
        let tape = config.tape.clone().map(Tape::Unopened);
        let beside = |tape: &PathBuf| Tape::Unopened(tape.with_file_name(ANSWERS_JSONL));
        let answers = config.tape.as_ref().map(beside);
        Self {
            config,
            log: SeatLog::default(),
            gate,
            voice,
            minds: watch::Sender::default(),
            idle: watch::Sender::new(true),
            tape,
            answers,
            unplayed: VecDeque::new(),
            told: Vec::new(),
            client: None,
            resumed: false,
            ever_seated: false,
            place: None,
            waiting_for_seat: Vec::new(),
            waiting_for_page: Vec::new(),
            open: None,
            quitting: false,
            quit,
            ended: CancellationToken::new(),
        }
    }

    async fn run(mut self, mut rx: mpsc::Receiver<SeatMsg>, stop: CancellationToken) {
        while let Some(message) = tokio::select! {
            () = stop.cancelled() => None,
            message = rx.recv() => message,
        } {
            self.handle(message);
            let idle = self.open.is_some() || self.client.is_none();
            self.idle
                .send_if_modified(|now| std::mem::replace(now, idle) != idle);
        }
        self.ended.cancel();
        // An open ask ends as quit; the window's socket closes as for a table that ended.
        if let Some(open) = self.open.take() {
            let _ = open.reply.send(quit());
        }
        if let Some((_, out)) = self.client.take() {
            let _ = out.try_send(Outgoing::Close(1001, "the table stopped"));
        }
    }

    fn handle(&mut self, message: SeatMsg) {
        match message {
            SeatMsg::Connect { conn, out } => self.connected(conn, out),
            SeatMsg::Frame { conn, text } => {
                if self.client.as_ref().is_some_and(|(c, _)| *c == conn) {
                    self.received(&text);
                }
            }
            SeatMsg::Gone { conn } => {
                if self.client.as_ref().is_some_and(|(c, _)| *c == conn) {
                    self.client = None;
                }
            }
            SeatMsg::Show(event) => {
                let seq = self.log.event(event.clone());
                self.gate.see(&event);
                if let TableEvent::Situation {
                    place: Some(place), ..
                } = &event
                {
                    self.place = Some(place.name.clone());
                }
                let line = TapeLine::Event {
                    seq,
                    seat: &self.config.handle,
                    event: &event,
                };
                write(&mut self.tape, &line);
                if !self.unplayed.is_empty() && !is_lost_line(&event) {
                    self.told.push(event.clone());
                }
                self.send(&HostMessage::Event { seq, event });
            }
            SeatMsg::Ask { id, prompt, reply } => {
                if self.quitting {
                    let _ = reply.send(quit());
                    return;
                }
                let given = self.unplayed_to(&prompt);
                self.open = Some(OpenAsk {
                    id: id.clone(),
                    reply,
                });
                self.emit(HostMessage::Ask {
                    id: id.clone(),
                    prompt,
                });
                if let Some(intent) = given {
                    self.answered(&id, intent, None);
                }
            }
            SeatMsg::Busy(waits) => self.emit(waits.message()),
            SeatMsg::StopAsking(why) => {
                self.quitting = true;
                self.ended.cancel();
                if let Some(open) = self.open.take() {
                    self.log.closed();
                    let _ = open.reply.send(quit());
                }
                if why.is_some() {
                    self.emit(Waits::line(why).message());
                }
            }
            SeatMsg::Preview(text) => self.emit(HostMessage::Preview { text }),
            SeatMsg::Unnarrated => self.emit(HostMessage::Unnarrated {}),
            SeatMsg::Answering(on) => self.emit(HostMessage::Answering { on }),
            // Suggestions belong to the open ask: once it is answered they are nobody's.
            SeatMsg::Suggest { state, rows } => {
                if self.open.is_some() {
                    self.emit(HostMessage::Suggest { state, rows });
                }
            }
            SeatMsg::Status(reply) => {
                let _ = reply.send(SeatStatus {
                    seated: self.client.is_some(),
                    ever_seated: self.ever_seated,
                    place: self.place.clone(),
                });
            }
            SeatMsg::Settled(reply) => {
                let _ = reply.send(self.unplayed.iter().cloned().collect());
            }
            SeatMsg::WhenSeated(reply) => {
                if self.ever_seated {
                    let _ = reply.send(());
                } else {
                    self.waiting_for_seat.push(reply);
                }
            }
            SeatMsg::WhenPageSent(reply) => {
                if self.resumed {
                    let _ = reply.send(());
                } else {
                    self.waiting_for_page.push(reply);
                }
            }
        }
    }

    fn connected(&mut self, conn: u64, out: Outbox) {
        if let Some((_, before)) = self.client.take() {
            let _ = before.try_send(Outgoing::Close(CLOSE_REPLACED, "replaced"));
        }
        self.client = Some((conn, out));
        self.resumed = false;
        self.ever_seated = true;
        for waiting in self.waiting_for_seat.drain(..) {
            let _ = waiting.send(());
        }
        let wire = wires::seat();
        self.send(&HostMessage::Hello {
            wire: wire.version,
            hash: wire.hash,
            seq: Some(self.log.seq()),
            run: self.config.run.clone(),
            language: self.config.language,
            handle: self.config.handle.clone(),
            title: self.config.title.clone(),
            names: self.config.names.clone(),
        });
    }

    fn received(&mut self, text: &str) {
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            return self.refuse("not JSON");
        };
        let Some(message) = serde_json::from_value::<PageMessage>(value)
            .ok()
            .filter(well_formed)
        else {
            return self.refuse("not a seat-wire message");
        };
        match message {
            PageMessage::Resume { .. } if self.resumed => {
                self.refuse("one resume per connection");
            }
            PageMessage::Resume { seq } => {
                self.resumed = true;
                self.voice.send_if_modified(|v| {
                    let unsaid = v.is_none();
                    v.get_or_insert_default();
                    unsaid
                });
                let texts = self.log.resume(seq).iter().map(to_text).collect();
                self.put(Outgoing::Batch(texts));
                for waiting in self.waiting_for_page.drain(..) {
                    let _ = waiting.send(());
                }
            }
            PageMessage::Intent {
                id,
                intent,
                suggestions,
            } => {
                if !self.answered(&id, intent, suggestions) {
                    self.refuse(&format!("no open ask {id}"));
                }
            }
            PageMessage::Voice { voice } => {
                self.voice.send_replace(Some(voice));
            }
            PageMessage::Minds {
                narrator_model,
                players_effort,
            } => {
                let asked = Minds {
                    narrator_model,
                    players_effort,
                };
                self.minds.send_if_modified(|minds| {
                    let changed = *minds != asked;
                    *minds = asked;
                    changed
                });
            }
            PageMessage::Command {
                name: PageCommand::Quit,
            } => {
                self.log.closed();
                self.quit.cancel();
                self.ended.cancel();
                match self.open.take() {
                    Some(open) => {
                        let _ = open.reply.send(quit());
                    }
                    None => self.quitting = true,
                }
            }
        }
    }

    /// Closes the ask `id` with `intent`, written down first; false when it is not the open one.
    fn answered(
        &mut self,
        id: &str,
        intent: PlayerIntent,
        suggestions: Option<SuggestionsMet>,
    ) -> bool {
        let Some(open) = self.open.take_if(|open| open.id == id) else {
            return false;
        };
        let given = Given {
            ask: open.id,
            intent,
        };
        write(&mut self.answers, &given);
        self.log.closed();
        let _ = open.reply.send(Answer {
            intent: given.intent,
            suggestions,
        });
        true
    }

    /// The struck beat's answer to this question, when it is still that question: the same prompt
    /// over the same list, after the same words, since a question is often in the Narrator's. The
    /// first that is not drops the rest: the game went another way.
    fn unplayed_to(&mut self, prompt: &HumanPrompt) -> Option<PlayerIntent> {
        let told = std::mem::take(&mut self.told);
        let next = self.unplayed.pop_front()?;
        if next.prompt == *prompt && next.list.as_ref() == self.log.list() && next.told == told {
            return Some(next.intent);
        }
        self.unplayed.clear();
        None
    }

    fn refuse(&mut self, why: &str) {
        self.send(&HostMessage::Refused {
            why: why.to_owned(),
        });
    }

    /// Keeps a message other than an event in the log, then sends it.
    fn emit(&mut self, message: HostMessage) {
        self.log.message(&message);
        let line = TapeLine::Message {
            seat: &self.config.handle,
            message: &message,
        };
        write(&mut self.tape, &line);
        self.send(&message);
    }

    fn send(&mut self, message: &HostMessage) {
        self.put(Outgoing::Text(to_text(message)));
    }

    fn put(&mut self, item: Outgoing) {
        if let Some((_, out)) = &self.client
            && out.try_send(item).is_err()
        {
            // Too slow, or gone: the window is dropped and comes back with `resume`.
            self.client = None;
        }
    }
}

/// Appends one line to `seat-wire.jsonl` or `answers.jsonl`. A tape that cannot be written is said
/// once on stderr and then left: the table plays on, and the run's audit finds the tape short.
fn write(tape: &mut Option<Tape>, line: &impl Serialize) {
    let Some(open) = tape.take() else {
        return;
    };
    let file = match open {
        Tape::Open(file) => Ok(file),
        Tape::Unopened(ref path) => OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|error| format!("{}: {error}", path.display())),
    };
    // Written straight from the types, never through a `Value`, which would widen an `f32`.
    let text = serde_json::to_string(line).expect("seat messages serialize");
    let written = file.and_then(|mut file| {
        writeln!(file, "{text}")
            .map(|()| file)
            .map_err(|error| error.to_string())
    });
    match written {
        Ok(file) => *tape = Some(Tape::Open(file)),
        Err(error) => eprintln!("the seat's tape is not written, it stops here: {error}"),
    }
}

fn to_text(message: &HostMessage) -> String {
    serde_json::to_string(message).expect("seat messages serialize")
}

/// The checks a schema does not make: a text of 1 to 2000 characters, numbers from 1.
fn well_formed(message: &PageMessage) -> bool {
    let (intent, suggestions) = match message {
        PageMessage::Intent {
            intent,
            suggestions,
            ..
        } => (intent, suggestions),
        PageMessage::Minds { narrator_model, .. } => {
            return narrator_model.as_deref().is_none_or(model_name);
        }
        _ => return true,
    };
    if suggestions
        .as_ref()
        .is_some_and(|met| met.tapped.contains(&0))
    {
        return false;
    }
    match intent {
        PlayerIntent::Text { text, suggestion } => {
            // Counted as the TS wire counts: UTF-16 units.
            (1..=MAX_TEXT).contains(&text.encode_utf16().count())
                && suggestion.as_ref().is_none_or(|s| s.n >= 1)
        }
        PlayerIntent::Option { number } => *number >= 1,
        _ => true,
    }
}

/// Whether `name` could name a model: it goes into a request as it is.
fn model_name(name: &str) -> bool {
    (1..=MAX_MODEL).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
}

/// One entry of the log: an event with its number, or an `ask` or `unnarrated` sent after `at`
/// events.
#[derive(Debug, Clone)]
enum Entry {
    Event { seq: u64, event: TableEvent },
    Placed { at: u64, message: HostMessage },
}

/// The line that says a moment was lost: the opening's own, so no part of what a question was
/// asked after.
fn is_lost_line(event: &TableEvent) -> bool {
    let TableEvent::Info { title, text, .. } = event else {
        return false;
    };
    let said = |language| words::Seat(language).lost_beat() == text;
    title.is_empty() && (said(Language::En) || said(Language::Ru))
}

impl Entry {
    /// The table told the player something: a line of the story, a roll, a question or a note.
    fn is_told(&self) -> bool {
        use TableEvent::{Engine, Info, Narration, Question, Reaction, Speech};
        let Entry::Event { event, .. } = self else {
            return false;
        };
        matches!(
            event,
            Narration { .. }
                | Speech { .. }
                | Engine { .. }
                | Question { .. }
                | Reaction { .. }
                | Info { .. }
        )
    }
}

/// What a window is sent again when it comes back (TS `SeatLog`, CON-42): every event, and every
/// `unnarrated` and `ask`, in the order sent; then what stands now.
#[derive(Debug, Default)]
pub struct SeatLog {
    entries: Vec<Entry>,
    events: u64,
    open: Option<HostMessage>,
    busy: Option<HostMessage>,
    preview: Option<String>,
    answering: bool,
    suggest: Option<HostMessage>,
}

impl SeatLog {
    /// The last event's number: 0 before the first.
    pub fn seq(&self) -> u64 {
        self.events
    }

    /// Numbers the event and keeps it; gives its `seq`. A narration ends the line that was being
    /// written, as it does on the page.
    pub fn event(&mut self, event: TableEvent) -> u64 {
        if matches!(event, TableEvent::Narration { .. }) {
            self.preview = None;
        }
        self.events += 1;
        self.entries.push(Entry::Event {
            seq: self.events,
            event,
        });
        self.events
    }

    /// Keeps a message other than an event as what a resume must say again.
    pub fn message(&mut self, message: &HostMessage) {
        match message {
            HostMessage::Ask { .. } => {
                self.open = Some(message.clone());
                self.suggest = None;
                self.place(message);
            }
            HostMessage::Unnarrated {} => self.place(message),
            HostMessage::Busy { on, .. } => self.busy = on.is_some().then(|| message.clone()),
            HostMessage::Preview { text } => self.preview.clone_from(text),
            HostMessage::Answering { on } => self.answering = *on,
            HostMessage::Suggest { .. } => self.suggest = Some(message.clone()),
            _ => {}
        }
    }

    /// Reads the lines of a tape, as if they had just been sent.
    fn read(&mut self, tape: &str) -> Result<(), String> {
        for line in tape.lines() {
            match serde_json::from_str(line).map_err(|e| format!("{SEAT_WIRE_JSONL}: {e}"))? {
                TapeRead::Event { event } => {
                    self.event(event);
                }
                TapeRead::Message { message } => self.message(&message),
            }
        }
        Ok(())
    }

    /// Every event, in order.
    fn events(&self) -> impl Iterator<Item = &TableEvent> {
        self.entries.iter().filter_map(|entry| match entry {
            Entry::Event { event, .. } => Some(event),
            Entry::Placed { .. } => None,
        })
    }

    /// The last list the window was sent.
    fn list(&self) -> Option<&TableEvent> {
        let mut back = self.entries.iter().rev();
        back.find_map(|entry| match entry {
            Entry::Event { event, .. } if matches!(event, TableEvent::Options { .. }) => {
                Some(event)
            }
            _ => None,
        })
    }

    /// The number of the last ask.
    fn asks(&self) -> u64 {
        let number = |entry: &Entry| match entry {
            Entry::Placed {
                message: HostMessage::Ask { id, .. },
                ..
            } => id.strip_prefix('a')?.parse().ok(),
            _ => None,
        };
        self.entries.iter().rev().find_map(number).unwrap_or(0)
    }

    fn place(&mut self, message: &HostMessage) {
        self.entries.push(Entry::Placed {
            at: self.events,
            message: message.clone(),
        });
    }

    /// The open ask was answered, or ended.
    pub fn closed(&mut self) {
        self.open = None;
    }

    /// What a window that has every event up to `seq` is sent again: each later event, and each
    /// `ask` and `unnarrated` sent since that event, in place; then what stands now. The open ask
    /// comes again even when it was sent before `seq`.
    pub fn resume(&self, seq: u64) -> Vec<HostMessage> {
        let mut out = Vec::new();
        for entry in &self.entries {
            match entry {
                Entry::Event { seq: s, event } if *s > seq => out.push(HostMessage::Event {
                    seq: *s,
                    event: event.clone(),
                }),
                Entry::Placed { at, message } if *at >= seq => out.push(message.clone()),
                _ => {}
            }
        }
        if let Some(open) = &self.open
            && !out.contains(open)
        {
            out.push(open.clone());
        }
        // A busy or preview line that stands is sent again; a cleared one is not sent.
        if let Some(busy) = &self.busy {
            out.push(busy.clone());
        }
        if let Some(text) = &self.preview {
            out.push(HostMessage::Preview {
                text: Some(text.clone()),
            });
        }
        if self.answering {
            out.push(HostMessage::Answering { on: true });
        }
        if let (Some(_), Some(suggest)) = (&self.open, &self.suggest) {
            out.push(suggest.clone());
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use nat20_runtime::OUTBOX;

    fn line(text: impl Into<String>) -> TableEvent {
        TableEvent::Narration {
            speaker: "dm".into(),
            text: text.into(),
            to: None,
            rolls: None,
        }
    }

    fn ask(id: &str) -> HostMessage {
        HostMessage::Ask {
            id: id.into(),
            prompt: HumanPrompt::Explore {},
        }
    }

    /// `stop_asking` answers the open ask and every later one with `quit`.
    #[tokio::test]
    async fn stopping_the_asks_answers_quit() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let open = seat.ask_open(HumanPrompt::Explore {}).await;
        seat.stop_asking(Some("The time is up.".into())).await;
        tokio::time::timeout(std::time::Duration::from_secs(5), seat.ended().cancelled())
            .await
            .expect("the seat's end is told when the table stops asking");
        assert_eq!(open.answer().await, quit());
        assert_eq!(seat.ask(HumanPrompt::Explore {}).await, quit().intent);
    }

    /// An answer of a struck beat is given again to the question it was to, and to no other: the
    /// Narrator may ask something else at the same prompt.
    #[tokio::test]
    async fn a_struck_beats_answer_is_given_only_to_its_own_question() {
        let text = |text: &str| PlayerIntent::Text {
            text: text.into(),
            suggestion: None,
        };
        let answer = |told: &[&str], said: &str| Unplayed {
            prompt: HumanPrompt::Explore {},
            list: None,
            told: told.iter().map(|words| line(*words)).collect(),
            intent: text(said),
        };
        for (asked, same) in [("Which door?", true), ("Do you pay?", false)] {
            let config = SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            };
            let past = Past {
                log: SeatLog::default(),
                unplayed: [
                    answer(&[], "I go in."),
                    answer(&["Which door?"], "The left one."),
                ]
                .into(),
                lost: false,
            };
            let seat = SeatHandle::reopen(config, past, CancellationToken::new());
            assert_eq!(seat.ask(HumanPrompt::Explore {}).await, text("I go in."));
            seat.show(line(asked)).await;
            let mut open = seat.ask_open(HumanPrompt::Explore {}).await;
            assert_eq!(seat.settled().await, []);
            let given = open.answer.try_recv().ok().map(|given| given.intent);
            let expected = same.then(|| text("The left one."));
            assert_eq!(given, expected, "{asked}");
        }
    }

    /// The table waits on the human while an ask is open or no window is at the seat (AGT-196).
    #[tokio::test]
    async fn the_seat_is_idle_while_the_table_waits_on_the_human() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let mut idle = seat.idle();
        assert!(*idle.borrow(), "nobody has come");
        let mut becomes = async |want: bool| {
            tokio::time::timeout(
                std::time::Duration::from_secs(5),
                idle.wait_for(|now| *now == want),
            )
            .await
            .expect("the seat says so")
            .expect("the seat is there");
        };
        let (out, _rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        becomes(false).await;
        let open = seat.ask_open(HumanPrompt::Explore {}).await;
        becomes(true).await;
        seat.frame(
            1,
            r#"{"type":"intent","id":"a1","intent":{"kind":"text","text":"We walk on."}}"#.into(),
        )
        .await;
        assert!(matches!(open.wait().await, PlayerIntent::Text { .. }));
        becomes(false).await;
        seat.gone(1).await;
        becomes(true).await;
    }

    /// The window's quit with no ask open still reaches a table waiting on something else.
    #[tokio::test]
    async fn a_quit_with_no_ask_open_is_heard() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let (out, _rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        seat.frame(1, r#"{"type":"command","name":"quit"}"#.into())
            .await;
        tokio::time::timeout(std::time::Duration::from_secs(5), seat.ended().cancelled())
            .await
            .expect("the seat's end is told on a quit");
        tokio::time::timeout(std::time::Duration::from_secs(5), seat.quit_asked())
            .await
            .expect("the quit is heard");
        assert_eq!(seat.ask(HumanPrompt::Explore {}).await, quit().intent);
    }

    /// What the window says of the ask's suggestions comes with the answer, whatever the answer
    /// is, and one that says nothing of them is taken as before (AGT-181).
    #[tokio::test]
    async fn an_answer_says_what_became_of_the_suggestions() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let (out, _rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        let open = seat.ask_open(HumanPrompt::Explore {}).await;
        // No row is numbered 0, so this one is refused and the ask stays open.
        seat.frame(
            1,
            r#"{"type":"intent","id":"a1","intent":{"kind":"back"},"suggestions":{"seen":true,"tapped":[0]}}"#.into(),
        )
        .await;
        seat.frame(
            1,
            r#"{"type":"intent","id":"a1","intent":{"kind":"option","number":2},"suggestions":{"seen":true,"tapped":[2,1,2]}}"#.into(),
        )
        .await;
        assert_eq!(
            open.answer().await,
            Answer {
                intent: PlayerIntent::Option { number: 2 },
                suggestions: Some(SuggestionsMet {
                    seen: true,
                    tapped: vec![2, 1, 2],
                }),
            }
        );
        let open = seat.ask_open(HumanPrompt::Explore {}).await;
        seat.frame(
            1,
            r#"{"type":"intent","id":"a2","intent":{"kind":"back"}}"#.into(),
        )
        .await;
        assert_eq!(open.answer().await.suggestions, None);
    }

    #[tokio::test]
    async fn the_window_chooses_the_narrators_voice() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let mut voice = seat.voice();
        assert_eq!(*voice.borrow_and_update(), None, "no window yet");
        let (out, mut rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        seat.frame(1, r#"{"type":"voice","voice":"dare"}"#.into())
            .await;
        voice.changed().await.expect("the seat is there");
        assert_eq!(*voice.borrow_and_update(), Some(NarratorVoice::Dare));
        // The resume after it settles nothing anew.
        seat.frame(1, r#"{"type":"resume","seq":0}"#.into()).await;
        // A voice the table does not know is refused, and the last one stands.
        seat.frame(1, r#"{"type":"voice","voice":"shout"}"#.into())
            .await;
        assert!(matches!(rx.recv().await, Some(Outgoing::Text(_))), "hello");
        assert!(
            matches!(rx.recv().await, Some(Outgoing::Batch(_))),
            "resume"
        );
        let Some(Outgoing::Text(refused)) = rx.recv().await else {
            panic!("an unknown voice is refused");
        };
        assert!(refused.contains("not a seat-wire message"), "{refused}");
        assert_eq!(*voice.borrow(), Some(NarratorVoice::Dare));
    }

    /// A window says how the agents are to think; what is left out is the table's own again, and a
    /// name no model could have is refused (CON-142).
    #[tokio::test]
    async fn the_window_asks_how_the_agents_think() {
        let config = SeatConfig {
            run: "r".into(),
            language: Language::En,
            handle: "bren".into(),
            title: String::new(),
            names: None,
            tape: None,
        };
        let seat = SeatHandle::spawn(config, CancellationToken::new());
        let mut minds = seat.minds();
        let (out, mut rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        assert!(matches!(rx.recv().await, Some(Outgoing::Text(_))), "hello");
        let asked = r#"{"type":"minds","narrator_model":"gpt-6.3-astra","players_effort":"high"}"#;
        seat.frame(1, asked.into()).await;
        minds.changed().await.expect("the seat is there");
        let both = Minds {
            narrator_model: Some("gpt-6.3-astra".into()),
            players_effort: Some(PlayersEffort::High),
        };
        assert_eq!(*minds.borrow_and_update(), both);
        // The same again, as before each `resume`, is no change.
        seat.frame(1, asked.into()).await;
        for refused in [
            r#"{"type":"minds","narrator_model":""}"#,
            r#"{"type":"minds","narrator_model":"a model"}"#,
            r#"{"type":"minds","players_effort":"most"}"#,
        ] {
            seat.frame(1, refused.into()).await;
            let Some(Outgoing::Text(why)) = rx.recv().await else {
                panic!("{refused} is refused");
            };
            assert!(why.contains("not a seat-wire message"), "{why}");
        }
        assert!(!minds.has_changed().expect("the seat is there"));
        seat.frame(1, r#"{"type":"minds"}"#.into()).await;
        minds.changed().await.expect("the seat is there");
        assert_eq!(*minds.borrow(), Minds::default());
    }

    /// A window that says no voice is Plain from its `resume` on.
    #[tokio::test]
    async fn a_window_with_no_choice_is_plain() {
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            CancellationToken::new(),
        );
        let mut voice = seat.voice();
        let (out, _rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        seat.frame(1, r#"{"type":"resume","seq":0}"#.into()).await;
        voice.changed().await.expect("the seat is there");
        assert_eq!(*voice.borrow(), Some(NarratorVoice::Plain));
    }

    #[tokio::test]
    async fn a_resume_longer_than_the_outbox_keeps_the_window() {
        let stop = CancellationToken::new();
        let seat = SeatHandle::spawn(
            SeatConfig {
                run: "r".into(),
                language: Language::En,
                handle: "bren".into(),
                title: String::new(),
                names: None,
                tape: None,
            },
            stop.clone(),
        );
        for n in 0..OUTBOX + 500 {
            seat.show(line(n.to_string())).await;
        }
        let (out, mut rx) = mpsc::channel(OUTBOX);
        seat.connect(1, out).await;
        seat.frame(1, r#"{"type":"resume","seq":0}"#.into()).await;
        seat.show(line("after")).await;
        assert!(matches!(rx.recv().await, Some(Outgoing::Text(_))), "hello");
        let Some(Outgoing::Batch(texts)) = rx.recv().await else {
            panic!("the resume comes as one batch");
        };
        assert_eq!(texts.len(), OUTBOX + 500);
        let Some(Outgoing::Text(after)) = rx.recv().await else {
            panic!("the window is still seated");
        };
        assert!(after.contains("after"));
        // A second resume on the same connection queues nothing but its refusal.
        seat.frame(1, r#"{"type":"resume","seq":0}"#.into()).await;
        let Some(Outgoing::Text(refused)) = rx.recv().await else {
            panic!("the second resume is refused");
        };
        assert!(refused.contains("one resume per connection"), "{refused}");
        stop.cancel();
    }

    #[test]
    fn a_resume_sends_what_came_after_and_what_stands() {
        let mut log = SeatLog::default();
        log.event(line("one"));
        let thinking = Waits {
            on: Some("Torva is thinking".into()),
            who: vec!["torva".into(), "maren".into()],
            lands: Some("torva".into()),
        }
        .message();
        log.message(&thinking);
        log.event(line("two"));
        log.message(&ask("a1"));
        let again = log.resume(1);
        assert_eq!(
            again,
            vec![
                HostMessage::Event {
                    seq: 2,
                    event: line("two")
                },
                ask("a1"),
                thinking,
            ]
        );
        // The open ask comes again for a window that has every event.
        assert_eq!(log.resume(2)[0], ask("a1"));
        log.closed();
        assert_eq!(
            log.resume(2)[0],
            ask("a1"),
            "an ask after event 2 is in place"
        );
        assert_eq!(log.resume(3).len(), 1, "only the busy line stands");
        log.message(&Waits::default().message());
        assert!(log.resume(3).is_empty(), "a cleared wait is not sent");
    }

    /// The line being written stands for a window that comes back, until the line itself is told.
    #[test]
    fn a_resume_sends_no_line_that_is_told_already() {
        let mut log = SeatLog::default();
        let writes = HostMessage::Preview {
            text: Some("The wheel turns.".into()),
        };
        log.message(&writes);
        assert_eq!(log.resume(0), [writes]);
        log.event(line("The wheel turns. A wolf howls."));
        assert!(log.resume(1).is_empty(), "the line took its place");
    }
}
