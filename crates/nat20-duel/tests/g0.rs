//! The first cut of the Godmother's gate G0 (ENG-67): the seeded fight under the oak replays, and
//! the stand-in count of the sleepers adds up. The table of 200 seeds is `nat20-g0`'s to print.

use nat20_duel::g0::{FROM_ROUND, FightResult, Policy, Setup, row, run_fight, setups};

fn setup(policy: Policy, holds: bool) -> Setup {
    Setup {
        policy,
        surprise: false,
        arrival: true,
        holds,
        sleepers: 4,
        cut_actions: 1,
    }
}

fn adds_up(setup: Setup, result: &FightResult) {
    assert!(!result.stalemate, "{setup:?}: {result:?}");
    assert!(result.lost_to_count <= setup.sleepers, "{result:?}");
    if result.won {
        assert_eq!(result.saved, setup.sleepers - result.lost_to_count);
        let fell = result.fell_in_round.expect("a won fight has her fall");
        // Nobody dies of the count in a fight she falls in before it starts.
        if fell <= FROM_ROUND {
            assert_eq!(result.lost_to_count, 0, "{result:?}");
        }
    } else {
        assert_eq!(result.saved, 0, "{result:?}");
        assert_eq!(result.fell_in_round, None, "{result:?}");
    }
}

/// The same seed plays the same fight, with the engine's policy on the Godmother: every roll is
/// the engine's and seeded.
#[test]
fn all_on_her_replays_by_seed() {
    let setup = setup(Policy::AllOnHer, false);
    let first = run_fight(setup, 1);
    let again = run_fight(setup, 1);
    assert_eq!(format!("{first:?}"), format!("{again:?}"));
    adds_up(setup, &first);
    // Nobody cuts under this policy, so every sleeper the count reaches is lost.
    if first.won && first.fell_in_round.is_some_and(|r| r > FROM_ROUND) {
        assert!(first.lost_to_count > 0, "{first:?}");
    }
}

/// "Cut first" against a Godmother who holds the far wall: the harness plays her turns through
/// the same engine options, and the result adds up.
#[test]
fn cut_first_against_a_godmother_who_holds() {
    let setup = setup(Policy::CutFirst, true);
    let result = run_fight(setup, 2);
    adds_up(setup, &result);
}

/// The table has a row for each cell ENG-67 names, and a row reads its fights.
#[test]
fn the_table_covers_both_policies_and_every_variant() {
    let all = setups();
    for policy in [Policy::AllOnHer, Policy::CutFirst] {
        for holds in [false, true] {
            for arrival in [false, true] {
                for surprise in [false, true] {
                    for sleepers in [3, 4] {
                        assert!(all.iter().any(|s| s.policy == policy
                            && s.holds == holds
                            && s.arrival == arrival
                            && s.surprise == surprise
                            && s.sleepers == sleepers
                            && s.cut_actions == 1));
                    }
                }
            }
        }
    }
    let setup = setup(Policy::CutFirst, true);
    let fight = |seed, won, fell_in_round, saved| FightResult {
        seed,
        won,
        stalemate: false,
        fell_in_round,
        rounds: 6,
        saved,
        lost_to_count: 4 - saved,
        party_down: 1,
        web_turns: 2,
    };
    let text = row(
        setup,
        &[
            fight(1, true, Some(3), 4),
            fight(2, true, Some(6), 3),
            fight(3, false, None, 0),
            fight(4, true, Some(5), 4),
        ],
    );
    assert_eq!(
        text,
        "| holds the far wall | cut first | 1 a cocoon | yes | no | 4 | 2 (50%) | 1 (25%) | 1 (25%) | 5 | 2.8 | 1.0 | 2.0 |\n"
    );
}
