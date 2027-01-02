//! Whom the party can face: the cap on a creature no pack entry names (API-132, design
//! `trust-the-narrator` §6, rule B2), by the SRD's own encounter table.

use nat20_core::{
    components::level::{ChallengeRating, CharacterLevels},
    registry::rules::EncounterDifficulty,
};

use super::*;

impl Game {
    /// Refuses `monster` on `side` when its Challenge Rating is above the party's level, or when, as
    /// a foe, it would take the foes on their feet over the High budget for this party. A scene
    /// with no character in it has nobody to measure by, and refuses nothing.
    pub fn can_be_faced(&self, monster: &str, side: Side) -> Result<(), ApiError> {
        let levels = self.party_levels();
        let Some((rating, worth)) = crate::adapter::monster::measure(monster) else {
            return Ok(());
        };
        let Some(level) = levels.iter().copied().max() else {
            return Ok(());
        };
        if side == Side::Party {
            return Err(error(
                ErrorCode::BadRequest,
                "Only a creature that isn't on the party's side is measured against it.",
            ));
        }
        let budget = systems::experience::encounter_budget(&levels, EncounterDifficulty::High);
        let standing: u32 = self
            .scene
            .creatures
            .iter()
            .filter(|c| c.side == Side::Hostile)
            .filter(|c| life_state_name(&self.engine, c.entity) == "normal")
            .map(|c| systems::experience::worth(&self.engine.world, c.entity))
            .sum();
        let left = budget.saturating_sub(standing);
        if rating <= ChallengeRating::Full(level) && (side != Side::Hostile || worth <= left) {
            return Ok(());
        }
        Err(rejected(
            RejectReason::ConditionNotMet,
            format!(
                "{monster} (Challenge Rating {rating}, {worth} XP) is more than this party can face now. What fits: Challenge Rating {level} at most, and {left} XP of foes at most beside those on their feet."
            ),
        ))
    }

    /// The level of each character on the party's side, standing or not.
    fn party_levels(&self) -> Vec<u8> {
        let party = self
            .scene
            .creatures
            .iter()
            .filter(|c| c.side == Side::Party);
        party
            .filter_map(|c| {
                let levels = self.engine.world.get::<&CharacterLevels>(c.entity).ok()?;
                Some(levels.total_level())
            })
            .collect()
    }
}
