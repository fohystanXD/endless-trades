use horizon_mod_sdk::server::{Registration, ServerMod, entities, players, server_commands};
use std::collections::{HashMap, HashSet};

/// How often the mod looks for traders, in ticks (20 a second).
const EVERY: u64 = 40;
/// Traders this close to a player are changed, in blocks.
const RADIUS: f64 = 12.0;
/// Most traders changed in one look.
const MAX_PER_LOOK: usize = 30;
/// How many times one trade can be used before it locks.
const MAX_USES: i32 = 1_000_000;
/// Operator level the commands run at.
const OP: u8 = 2;
/// Wait before a trader is looked at again, in ticks: after a change, and after no change.
const AFTER_CHANGE: u64 = 100;
const AFTER_NOTHING: u64 = 200;

/// The mobs that sell things.
fn sells(kind: &str) -> bool {
    kind == "minecraft:villager" || kind == "minecraft:wandering_trader"
}

/// The commands for the trader `uuid`: every trade gets the high limit, and its demand goes back to
/// zero, which is what makes a price rise as a trade is used. Hero of the Village and other
/// reputation prices are left as they are.
fn commands_for(uuid: &str) -> [String; 2] {
    [
        format!("data modify entity {uuid} Offers.Recipes[].maxUses set value {MAX_USES}"),
        format!("data modify entity {uuid} Offers.Recipes[].demand set value 0"),
    ]
}

struct Endless {
    /// The tick each trader is next looked at.
    next: HashMap<String, u64>,
}

impl ServerMod for Endless {
    fn init() -> Result<(Self, Registration), String> {
        Ok((Endless { next: HashMap::new() }, Registration::new().on_tick()))
    }

    fn tick(&mut self, tick: u64) {
        if tick % EVERY != 0 {
            return;
        }
        if self.next.len() > 5000 {
            self.next.clear();
        }
        let mut seen: HashSet<String> = HashSet::new();
        for player in players::online() {
            for e in entities::nearby(&player.dimension, player.x, player.y, player.z, RADIUS) {
                if !sells(&e.kind) || self.next.get(&e.uuid).is_some_and(|t| *t > tick) || !seen.insert(e.uuid.clone()) {
                    continue;
                }
                if seen.len() > MAX_PER_LOOK {
                    return;
                }
                // It fails when the trader has no trades yet, or nothing needed changing.
                let mut changed = false;
                for line in commands_for(&e.uuid) {
                    changed |= server_commands::run(&line, None, OP).is_ok();
                }
                self.next.insert(e.uuid, tick + if changed { AFTER_CHANGE } else { AFTER_NOTHING });
            }
        }
    }
}

horizon_mod_sdk::export_server_mod!(Endless);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_traders_are_changed() {
        assert!(sells("minecraft:villager"));
        assert!(sells("minecraft:wandering_trader"));
        assert!(!sells("minecraft:zombie_villager"));
        assert!(!sells("minecraft:cow"));
    }

    #[test]
    fn the_commands_reach_every_trade() {
        let c = commands_for("11111111-2222-3333-4444-555555555555");
        assert_eq!(
            c[0],
            "data modify entity 11111111-2222-3333-4444-555555555555 Offers.Recipes[].maxUses set value 1000000"
        );
        assert_eq!(
            c[1],
            "data modify entity 11111111-2222-3333-4444-555555555555 Offers.Recipes[].demand set value 0"
        );
    }
}
