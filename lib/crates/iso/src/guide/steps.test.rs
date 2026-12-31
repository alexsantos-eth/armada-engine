use super::*;

#[test]
fn it_walks_through_every_step_in_order() {
    let mut guide = Guide::landing();
    assert!(!guide.follow(GuideFacts::default()));
    let mut facts = GuideFacts::default();
    let mut seen = vec![guide.step];
    let deeds: [fn(&mut GuideFacts); 17] = [
        |facts| facts.ship_seen = true,
        |facts| facts.gathered = true,
        |facts| facts.rich = true,
        |facts| facts.tooled = true,
        |facts| facts.picked = true,
        |facts| facts.quarried = true,
        |facts| facts.lumbered = true,
        |facts| facts.grassed = true,
        |facts| facts.compassed = true,
        |facts| facts.stocked = true,
        |facts| facts.built = true,
        |facts| facts.upgraded = true,
        |facts| facts.held = true,
        |facts| facts.clock_lumbered = true,
        |facts| facts.clock_grassed = true,
        |facts| facts.clocked = true,
        |facts| facts.clock_closed = true,
    ];
    for deed in deeds {
        deed(&mut facts);
        assert!(guide.follow(facts));
        seen.push(guide.step);
    }
    let all: Vec<_> = GUIDE_STEPS.into_iter().map(Some).chain([None]).collect();
    assert_eq!(seen, all);
}

#[test]
fn it_never_goes_back() {
    let mut guide = Guide::at(GuideStep::Tool);
    assert!(!guide.follow(GuideFacts::default()));
    assert_eq!(guide.step, Some(GuideStep::Tool));
}

#[test]
fn what_was_done_out_of_order_counts() {
    let mut guide = Guide::landing();
    let facts = GuideFacts {
        built: true,
        ..GuideFacts::default()
    };
    assert!(guide.follow(facts));
    assert_eq!(guide.step, Some(GuideStep::Upgrade));
}

#[test]
fn the_first_raid_waits_but_not_for_ever() {
    let mut guide = Guide::landing();
    assert!(guide.holds_raids(1));
    assert!(!guide.holds_raids(GUIDE_WAITS));
    assert!(!Guide::at(GuideStep::Raid).holds_raids(1));
    assert!(!Guide::over().holds_raids(1));
}

#[test]
fn time_stands_still_until_the_guide_is_ready_for_the_first_raid() {
    let mut guide = Guide::landing();
    assert!(guide.freezes_time());
    assert!(!Guide::at(GuideStep::Raid).freezes_time());
    assert!(!Guide::at(GuideStep::Clock).freezes_time());
    assert!(!Guide::over().freezes_time());
    guide.holds_raids(GUIDE_WAITS);
    assert!(!guide.freezes_time());
}

#[test]
fn every_step_has_its_text_in_both_languages() {
    for step in GUIDE_STEPS {
        let key = format!("guide.{}", step.key());
        assert_ne!(crate::i18n::tr(&key), key);
    }
}
