//! The tables' host in the cloud (CON-77, decision 0141): one Fly Machine a game, made through Fly's
//! Machines API from the image the lobby names, in an app no deploy touches. A game keeps the
//! Machine and the build it started with until it ends.

use std::{
    collections::HashMap,
    sync::Mutex,
    time::{Duration, Instant},
};

use nat20_seat_contract::GameOrder;
use reqwest::{Method, StatusCode};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::{
    Games, Later,
    machine::{LOBBY_VAR, ORDER_VAR, PASS_VAR},
    pass::Passes,
};

/// Fly's Machines API.
pub const API: &str = "https://api.machines.dev";

/// What a Machine's table is found by among the others.
const TABLE: &str = "nat20_table";

/// The wires a Machine keeps an image for. It never runs: Fly may drop an image no Machine has
/// (<https://fly.io/docs/blueprints/using-base-images-for-faster-deployments/>).
const KEEPS: &str = "nat20_keeps";

/// Seconds one question about a Machine's state may take; Fly holds it up to 60.
const LOOK: u64 = 20;

/// How the tables' Machines are made.
pub struct FlyConfig {
    /// [`API`].
    pub api: String,
    /// The app they are made in; nothing else runs there.
    pub app: String,
    /// The leave to make and stop Machines in that app, and in no other.
    pub token: String,
    /// Where they run.
    pub region: String,
    /// Each one's memory, in MB.
    pub memory_mb: u32,
    /// The lobby's own address, which a Machine calls.
    pub lobby: String,
    /// What each Machine shows there.
    pub passes: Passes,
    /// How long a table may take until a phone can sit down at it.
    pub patience: Duration,
    /// How long a table may take to put its story away before it is taken down.
    pub grace: Duration,
}

/// The tables on Fly.
pub struct Fly {
    config: FlyConfig,
    http: reqwest::Client,
    /// The tables started here, by their id.
    started: Mutex<HashMap<String, Started>>,
}

/// A table that starts, or runs.
enum Started {
    /// Who waits for it to be ready.
    Waiting(oneshot::Sender<String>),
    /// It was ready at this link.
    At(String),
}

/// A Machine as Fly lists it.
#[derive(Debug, Deserialize)]
struct Machine {
    id: String,
    state: String,
    #[serde(default)]
    config: Option<Made>,
}

/// What a Machine was made with.
#[derive(Debug, Deserialize)]
struct Made {
    #[serde(default)]
    metadata: HashMap<String, String>,
}

impl Machine {
    /// Whether its game runs, or is about to.
    fn plays(&self) -> bool {
        matches!(self.state.as_str(), "created" | "starting" | "started")
    }

    /// Whether it does nothing and only lies there.
    fn lies(&self) -> bool {
        matches!(
            self.state.as_str(),
            "stopped" | "failed" | "suspended" | "created"
        )
    }
}

/// What came back from Fly.
struct Answer {
    status: StatusCode,
    text: String,
}

impl Answer {
    fn read<T: DeserializeOwned>(self) -> Result<T, String> {
        if !self.status.is_success() {
            let why: String = self.text.chars().take(300).collect();
            return Err(format!("Fly answered {}: {why}", self.status));
        }
        serde_json::from_str(&self.text).map_err(|e| format!("Fly's answer: {e}"))
    }
}

impl Fly {
    /// The tables `config` describes, asked for with `http`.
    pub fn new(config: FlyConfig, http: reqwest::Client) -> Self {
        Self {
            config,
            http,
            started: Mutex::new(HashMap::new()),
        }
    }

    async fn ask(
        &self,
        method: Method,
        rest: String,
        body: Option<Value>,
    ) -> Result<Answer, String> {
        let FlyConfig {
            api, app, token, ..
        } = &self.config;
        let url = format!("{api}/v1/apps/{app}/machines{rest}");
        let mut asked = self.http.request(method, url).bearer_auth(token);
        asked = asked.timeout(Duration::from_secs(LOOK + 20));
        if let Some(body) = body {
            asked = asked.json(&body);
        }
        // The address in an error names the app and a Machine, no secret.
        let answer = asked.send().await.map_err(|e| format!("Fly: {e}"))?;
        let status = answer.status();
        let text = answer.text().await.map_err(|e| format!("Fly: {e}"))?;
        Ok(Answer { status, text })
    }

    /// The Machines marked `value` under `mark` that are not destroyed: of a table one, or none.
    async fn of(&self, mark: &str, value: &str) -> Result<Vec<Machine>, String> {
        let listed = self.ask(Method::GET, format!("?metadata.{mark}={value}"), None);
        listed.await?.read()
    }

    /// Makes a Machine that only holds `image` for `wires`.
    async fn hold(&self, wires: &str, image: &str) -> Result<(), String> {
        let asked = json!({
            "region": self.config.region,
            "skip_launch": true,
            "config": {
                "image": image,
                "restart": {"policy": "no"},
                "guest": {"cpu_kind": "shared", "cpus": 1, "memory_mb": 256},
                "metadata": {(KEEPS): wires},
            },
        });
        let made = self.ask(Method::POST, String::new(), Some(asked)).await?;
        made.read::<Machine>().map(|_| ())
    }

    /// What Fly is asked for `game`, from `image`.
    fn request(&self, game: &GameOrder, image: &str) -> Value {
        let config = &self.config;
        let order = serde_json::to_string(game).expect("an order serializes");
        let grace = format!("{}s", config.grace.as_secs());
        json!({
            "name": format!("game-{}", game.table),
            "region": config.region,
            "config": {
                "image": image,
                "init": {"cmd": ["game"]},
                "env": {
                    (ORDER_VAR): order,
                    (LOBBY_VAR): config.lobby,
                    (PASS_VAR): config.passes.of(&game.table),
                },
                "guest": {"cpu_kind": "shared", "cpus": 1, "memory_mb": config.memory_mb},
                // A game that fell over is opened again from its save, on a new Machine.
                "restart": {"policy": "no"},
                "auto_destroy": true,
                "metadata": {(TABLE): game.table},
                "stop_config": {"signal": "SIGTERM", "timeout": grace},
            },
        })
    }

    /// Ends with why, once Machine `id` runs no more.
    async fn fell(&self, id: &str) -> String {
        loop {
            let look = format!("/{id}/wait?state=stopped,destroyed,failed&timeout={LOOK}");
            match self.ask(Method::GET, look, None).await {
                Ok(Answer { status, .. })
                    if status.is_success() || status == StatusCode::NOT_FOUND =>
                {
                    return "its Machine ended before it was ready".into();
                }
                // Not yet, or Fly does not answer: whoever waits has a limit of their own.
                _ => tokio::time::sleep(Duration::from_secs(1)).await,
            }
        }
    }

    async fn make(
        &self,
        game: &GameOrder,
        image: &str,
        link: oneshot::Receiver<String>,
    ) -> Result<String, String> {
        let asked = self.ask(Method::POST, String::new(), Some(self.request(game, image)));
        let made: Machine = asked.await?.read()?;
        tokio::select! {
            link = link => link.map_err(|_| "another asked for the same table".to_owned()),
            why = self.fell(&made.id) => Err(why),
            () = tokio::time::sleep(self.config.patience) => {
                Err(format!("it was not ready in {} s", self.config.patience.as_secs()))
            }
        }
    }

    async fn end(&self, table: &str) -> Result<(), String> {
        let (since, mut asked) = (Instant::now(), false);
        // Once for the game to end by itself, and as long again for Fly to take it down.
        let (grace, most) = (self.config.grace, self.config.grace * 2);
        loop {
            let left = self.of(TABLE, table).await?;
            if left.is_empty() {
                return Ok(());
            }
            if since.elapsed() > most {
                return Err(format!("the Machine of table {table} does not go"));
            }
            for Machine { id, .. } in left.iter().filter(|m| m.lies() || since.elapsed() > grace) {
                self.ask(Method::DELETE, format!("/{id}?force=true"), None)
                    .await?;
            }
            if !asked {
                for Machine { id, .. } in left.iter().filter(|m| !m.lies()) {
                    let how =
                        json!({"signal": "SIGTERM", "timeout": format!("{}s", grace.as_secs())});
                    let stopping = self.ask(Method::POST, format!("/{id}/stop"), Some(how));
                    // One that starts this moment can't be stopped yet: it is asked again.
                    asked = stopping.await?.status.is_success();
                }
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        }
    }
}

impl Games for Fly {
    fn start<'a>(&'a self, game: &'a GameOrder, image: &'a str) -> Later<'a, String> {
        Box::pin(async move {
            let (ready, link) = oneshot::channel();
            let started = || self.started.lock().expect("started lock");
            started().insert(game.table.clone(), Started::Waiting(ready));
            let made = self.make(game, image, link).await;
            if made.is_err() {
                started().remove(&game.table);
            }
            made
        })
    }

    fn ready(&self, table: &str, link: String) -> bool {
        let mut started = self.started.lock().expect("started lock");
        match started.remove(table) {
            Some(Started::Waiting(waiting)) => {
                let heard = waiting.send(link.clone()).is_ok();
                if heard {
                    started.insert(table.into(), Started::At(link));
                }
                heard
            }
            // Said again: the answer to the first time was lost on its way.
            Some(Started::At(at)) => {
                let same = at == link;
                started.insert(table.into(), Started::At(at));
                same
            }
            None => false,
        }
    }

    fn keep<'a>(&'a self, wires: &'a str, image: Option<&'a str>) -> Later<'a, ()> {
        Box::pin(async move {
            // The new one first, so the image of an app that still asks is never without.
            let before = self.of(KEEPS, wires).await?;
            if let Some(image) = image {
                self.hold(wires, image).await?;
            }
            for Machine { id, .. } in before {
                let gone = self.ask(Method::DELETE, format!("/{id}?force=true"), None);
                let status = gone.await?.status;
                if !status.is_success() && status != StatusCode::NOT_FOUND {
                    return Err(format!(
                        "Fly answered {status} to a Machine that kept an image"
                    ));
                }
            }
            Ok(())
        })
    }

    fn runs<'a>(&'a self, table: &'a str) -> Later<'a, bool> {
        Box::pin(async move { Ok(self.of(TABLE, table).await?.iter().any(Machine::plays)) })
    }

    fn all(&self) -> Later<'_, Vec<String>> {
        Box::pin(async move {
            let there: Vec<Machine> = self.ask(Method::GET, String::new(), None).await?.read()?;
            // Any other Machine of the app is no table.
            let table = |m: Machine| m.config?.metadata.remove(TABLE);
            Ok(there.into_iter().filter_map(table).collect())
        })
    }

    fn stop<'a>(&'a self, table: &'a str) -> Later<'a, ()> {
        Box::pin(async move {
            self.end(table).await?;
            self.started.lock().expect("started lock").remove(table);
            Ok(())
        })
    }
}
