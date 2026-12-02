use super::*;
use crate::space::SystemId;

#[test]
fn every_planet_gets_the_game_seed() {
    for system in 0..4 {
        for index in 0..6 {
            let id = PlanetId {
                system: SystemId(system),
                index,
            };
            assert_eq!(world_seed_for(id, 1234), 1234);
        }
    }
}
