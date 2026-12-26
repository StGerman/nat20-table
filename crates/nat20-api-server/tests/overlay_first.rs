//! A pack is checked before any server starts, so a check may be the first read of core's
//! registries, and our overlay can only be added before it. One test, in a process of its own:
//! beside another, that one could have added the overlay first.

use nat20_api_server::adapter::game::check_ground_item;
use nat20_api_server::adapter::{Registered, registered};

#[test]
fn checking_a_find_first_leaves_our_overlay_in_the_registries() {
    check_ground_item("potion_of_healing").unwrap();
    let ours = "nat20_demo::species.goblin".to_owned();
    assert!(registered(Registered::Species).contains(&ours));
}
