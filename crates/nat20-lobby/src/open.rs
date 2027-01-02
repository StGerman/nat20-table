//! How a table is opened, put away and deleted. Everything done for one account is done in turn, so
//! two devices that ask at once leave one table running (decision 0141), and every step is in the
//! book before the next, so a lobby that goes down in the middle goes on from there.

use std::sync::Arc;

use nat20_seat_contract::{GameLeft, GameOrder, GamePlay, OpenStory, StoryOpened};
use tokio::sync::OwnedMutexGuard;

use crate::{
    Lobby,
    book::{Claim, Hero, NewStory, Story, Table},
    builds::Build,
    now,
};

/// Why a table did not open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotOpened {
    /// The account is being deleted.
    NoAccount,
    /// The account has no such story any more.
    NoStory,
    /// No such adventure or hero.
    NotFound(&'static str),
    /// The hero is in another story.
    HeroBusy,
    /// No build here that this app can talk to can open it.
    OtherBuild,
    /// As many tables run as may.
    Busy,
    /// Something did not answer; for the log only.
    Failed(String),
}

impl From<String> for NotOpened {
    fn from(why: String) -> Self {
        NotOpened::Failed(why)
    }
}

impl Lobby {
    /// Waits until nothing else is done for `account`.
    async fn turn(&self, account: &str) -> OwnedMutexGuard<()> {
        let lock = {
            let mut turns = self.turns.lock().expect("turns lock");
            turns.retain(|_, lock| Arc::strong_count(lock) > 1);
            turns.entry(account.to_owned()).or_default().clone()
        };
        lock.lock_owned().await
    }

    /// Opens what `account` asks for and gives the table's link. The table it had goes on when it is
    /// the one asked for, and is put away first when it is another. `wires` is what the app speaks,
    /// when it says.
    pub async fn open(
        &self,
        account: &str,
        ask: OpenStory,
        wires: Option<&str>,
    ) -> Result<StoryOpened, NotOpened> {
        let _turn = self.turn(account).await;
        let build = self.build_for(wires)?.ok_or(NotOpened::OtherBuild)?;
        let (mut story, language) = match ask {
            OpenStory::Arrivals { language } => (None, language),
            OpenStory::Continue { story } => {
                let story = self.book.story(account, &story)?;
                let story = story.filter(|story| story.opened);
                let story = story.ok_or(NotOpened::NoStory)?;
                let language = story.language;
                (Some(story), language)
            }
            OpenStory::New { .. } => {
                let story = self.begin(account, ask).await?;
                let language = story.language;
                (Some(story), language)
            }
        };
        let id = story.as_ref().map(|story| story.id.clone());
        let held = self.book.table(account)?;
        if let Some(held) = &held
            && held.story == id
            && let Some(link) = &held.link
            && self.talks(held.build, wires)?
            && self.games.runs(&held.id).await?
        {
            let link = link.clone();
            return Ok(StoryOpened { story: id, link });
        }
        // A save of a later build is no story to an earlier one, which would end it.
        let newer = |story: &Option<Story>| story.as_ref().is_some_and(|s| s.build > build.id);
        if newer(&story) {
            return Err(NotOpened::OtherBuild);
        }
        if let Some(held) = held {
            self.put_away(&held.id).await?;
            // It may have said that its story is over, or that another table played it last.
            if let Some(id) = &id {
                let again = self.book.story(account, id)?;
                story = Some(again.ok_or(NotOpened::NoStory)?);
                // It may have been told only now that it can save.
                if newer(&story) {
                    return Err(NotOpened::OtherBuild);
                }
            }
        }
        match self.start(account, story, language, build).await {
            Ok(link) => Ok(StoryOpened { story: id, link }),
            Err(why) => match &id {
                // Its Machine found that the story had been told to its end.
                Some(id) if self.book.story(account, id)?.is_none() => Err(NotOpened::NoStory),
                _ => Err(why),
            },
        }
    }

    /// Whether an app that speaks `wires` can sit down at a table of `build`.
    fn talks(&self, build: i64, wires: Option<&str>) -> Result<bool, String> {
        wires.map_or(Ok(true), |wires| self.book.speaks(build, wires))
    }

    /// The story `ask` begins: the one it began before, when it comes a second time. One that did not
    /// open then held nobody, so its hero is looked at again: they may be in another by now.
    async fn begin(&self, account: &str, ask: OpenStory) -> Result<Story, NotOpened> {
        let OpenStory::New {
            request,
            adventure,
            hero,
            language,
        } = ask
        else {
            return Err(NotOpened::NoStory);
        };
        let (adventure, hero) = match self.book.story_asked_as(account, &request)? {
            Some(story) if story.opened => return Ok(story),
            Some(story) => (story.adventure, story.own_hero),
            None => (adventure, hero),
        };
        let own = match hero {
            Some(id) => Some(self.free_hero(account, &id)?),
            None => None,
        };
        let studio = self.config.studio.clone();
        let offers =
            tokio::task::spawn_blocking(move || nat20_table::offers::offers(&studio, language));
        let offers = offers.await.map_err(|e| e.to_string())?.adventures;
        let offer = offers.into_iter().find(|offer| offer.id == adventure);
        let offer = offer.ok_or(NotOpened::NotFound("no such adventure"))?;
        let (own_hero, hero) = match (own, offer.hero) {
            (Some(own), None) if own.hero.travelled => {
                return Err(NotOpened::NotFound(
                    "only a hero with no story yet begins it",
                ));
            }
            (Some(own), _) => (Some(own.id), own.hero.name),
            (None, Some(hero)) => (None, hero.name),
            (None, None) => {
                return Err(NotOpened::NotFound("only a hero of your own begins it"));
            }
        };
        let new = NewStory {
            request,
            adventure,
            own_hero,
            title: offer.title,
            hero,
            language,
        };
        let begun = self.book.begin(account, &new, now())?;
        // The request began a story that is over, or was deleted.
        begun.ok_or(NotOpened::NoStory)
    }

    /// The hero `id` of `account`, when they are in no other story.
    fn free_hero(&self, account: &str, id: &str) -> Result<Hero, NotOpened> {
        let heroes = self.book.heroes(account)?;
        let own = heroes.into_iter().find(|own| own.id == id);
        let own = own.ok_or(NotOpened::NotFound("no such hero"))?;
        match own.story {
            Some(_) => Err(NotOpened::HeroBusy),
            None => Ok(own),
        }
    }

    /// Starts a table for `account`, which has none, and waits until it is ready.
    async fn start(
        &self,
        account: &str,
        story: Option<Story>,
        language: nat20_seat_contract::Language,
        build: Build,
    ) -> Result<String, NotOpened> {
        let table = Table {
            id: nat20_table::token::fresh(),
            account: account.to_owned(),
            story: story.as_ref().map(|story| story.id.clone()),
            link: None,
            build: build.id,
        };
        match self.book.claim(&table, self.config.max_tables, now())? {
            Claim::Yours => {}
            Claim::Full => return Err(NotOpened::Busy),
            Claim::Refused => return Err(NotOpened::NoAccount),
        }
        let game = GameOrder {
            table: table.id.clone(),
            account: table.account,
            play: story.map_or(GamePlay::Arrivals {}, |story| GamePlay::Story {
                story: story.id,
                adventure: story.adventure,
            }),
            language,
        };
        let refused = match self.games.start(&game, &build.image).await {
            Ok(link) if self.book.ready(&table.id, &link, now())? => return Ok(link),
            Ok(_) => NotOpened::NoAccount,
            Err(why) => NotOpened::Failed(why),
        };
        // What can't be stopped now stays in the book, and is stopped before the next one starts.
        if let Err(why) = self.put_away(&table.id).await {
            eprintln!("nat20-lobby: table {} did not start: {why}", table.id);
        }
        Err(refused)
    }

    /// Has `table` put its story away, and takes it out of the book once it is gone.
    async fn put_away(&self, table: &str) -> Result<(), String> {
        self.games.stop(table).await?;
        self.book.gone(table)
    }

    /// A table said how it leaves its story, because the player stopped, or came no more: it is put
    /// away, and its place is free for another. What it said is in the book already
    /// ([`crate::book::Book::left`]).
    pub async fn clear(&self, table: &str) -> Result<(), String> {
        let held = self.book.tables()?.into_iter().find(|t| t.id == table);
        let Some(held) = held else {
            return Ok(());
        };
        let _turn = self.turn(&held.account).await;
        self.put_away(table).await
    }

    /// What `table` says as it leaves its story.
    pub fn left(&self, table: &str, left: &GameLeft) -> Result<(), String> {
        self.book.left(table, left, now())
    }

    /// Takes a story off the account's list for good. False when it has no such story. What is kept
    /// for it goes now, or with [`Lobby::finish_deletions`].
    pub async fn delete_story(&self, account: &str, story: &str) -> Result<bool, String> {
        let _turn = self.turn(account).await;
        if !self.book.delete_story(account, story)? {
            return Ok(false);
        }
        if let Err(why) = self.purge(account, Some(story)).await {
            eprintln!("nat20-lobby: story {story} is not all deleted yet: {why}");
        }
        Ok(true)
    }

    /// Deletes an account in decision 0141's order: first nobody gets in any more, then its table
    /// goes, then what is kept, and its row last. True when all of it is gone; if not,
    /// [`Lobby::finish_deletions`] goes on.
    pub async fn delete_account(&self, account: &str) -> Result<bool, String> {
        // Before its turn: a table that is starting for it is not kept.
        self.book.delete_account(account)?;
        let _turn = self.turn(account).await;
        let purged = self.purge(account, None).await;
        if let Err(why) = &purged {
            eprintln!("nat20-lobby: account {account} is not all deleted yet: {why}");
        }
        Ok(purged.is_ok())
    }

    /// Everything of a story or an account that is marked for deletion; whoever calls has the turn.
    async fn purge(&self, account: &str, story: Option<&str>) -> Result<(), String> {
        if let Some(held) = self.book.table(account)?
            && (story.is_none() || held.story.as_deref() == story)
        {
            self.put_away(&held.id).await?;
        }
        self.records.delete(account, story).await?;
        match story {
            Some(story) => self.book.forget_story(story),
            None => self.book.forget_account(account),
        }
    }

    /// Goes on with every deletion that could not be finished. One that fails again waits for the
    /// next time.
    pub async fn finish_deletions(&self) -> Result<(), String> {
        for (account, story) in self.book.deleting()? {
            let _turn = self.turn(&account).await;
            if let Err(why) = self.purge(&account, story.as_deref()).await {
                eprintln!("nat20-lobby: account {account} is not all deleted yet: {why}");
            }
        }
        Ok(())
    }

    /// Puts the tables that run and the tables in the book on one footing (CON-100): what runs and is
    /// in no account's name is stopped, and what is in the book and no longer runs gives its place
    /// back. One that does not go is tried again the next time.
    pub async fn tidy(&self) -> Result<(), String> {
        // In this order: a table is in the book before its Machine is made, and until that is gone.
        let there = self.games.all().await?;
        let book = self.book.tables()?;
        for table in &there {
            if !book.iter().any(|held| held.id == *table) {
                eprintln!("nat20-lobby: table {table} is nobody's and is stopped");
                if let Err(why) = self.games.stop(table).await {
                    eprintln!("nat20-lobby: {why}");
                }
            }
        }
        for held in book {
            let _turn = self.turn(&held.account).await;
            // One that was starting runs by now, or is out of the book.
            let still = self.book.table(&held.account)?;
            if still.is_some_and(|still| still.id == held.id) && !self.games.runs(&held.id).await? {
                self.put_away(&held.id).await?;
            }
        }
        Ok(())
    }
}
