use super::*;

#[test]
fn what_hides_a_light_is_on_the_layer_of_the_entities() {
    assert_eq!(
        SpriteConfig::DEFAULT.standing_layer,
        crate::game::config::ENTITY_LAYER
    );
}
