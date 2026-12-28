use super::*;

#[test]
fn a_burn_bites_in_beats_until_it_is_over() {
    let mut ails = Ailments::default();
    assert!(ails.catch(Ailment::Burn, 2.0, 24));
    assert!(
        !ails.catch(Ailment::Burn, 1.0, 90),
        "a milder one adds nothing"
    );
    let taken: f64 = (0..60).map(|_| ails.step()).sum();
    assert_eq!(taken, 6.0);
    assert!(!ails.has(Ailment::Burn));
}

#[test]
fn the_hardest_bite_holds_and_never_shortens() {
    let mut ails = Ailments::default();
    ails.catch(Ailment::Venom, 1.0, 60);
    assert!(!ails.catch(Ailment::Venom, 3.0, 24), "it was already there");
    let taken: f64 = (0..60).map(|_| ails.step()).sum();
    assert_eq!(taken, 15.0);
}

#[test]
fn a_daze_shows_over_the_rest_and_holds_nobody_twice_in_a_row() {
    let mut ails = Ailments::default();
    assert_eq!(ails.shown(), None);
    ails.catch(Ailment::Burn, 1.0, 200);
    assert_eq!(ails.shown(), Some(Ailment::Burn));
    ails.catch(Ailment::Venom, 1.0, 200);
    assert_eq!(ails.shown(), Some(Ailment::Venom));
    assert!(ails.catch(Ailment::Daze, 0.0, 10));
    assert_eq!(ails.shown(), Some(Ailment::Daze));
    for _ in 0..10 {
        ails.step();
    }
    assert!(!ails.has(Ailment::Daze));
    assert!(!ails.catch(Ailment::Daze, 0.0, 10), "still steady");
    for _ in 0..DAZE_STEADY {
        ails.step();
    }
    assert!(ails.catch(Ailment::Daze, 0.0, 10));
}

#[test]
fn it_comes_on_and_wears_off_little_by_little() {
    let mut ails = Ailments::default();
    ails.catch(Ailment::Daze, 0.0, 40);
    assert_eq!(ails.strength(Ailment::Daze), 0.0);
    let felt: Vec<f64> = (0..40)
        .map(|_| {
            ails.step();
            ails.strength(Ailment::Daze)
        })
        .collect();
    assert_eq!(felt[20], 1.0);
    assert!(felt[2] < 1.0 && felt[37] < 1.0);
    assert_eq!(felt[39], 0.0);
}

#[test]
fn only_a_daze_sways_and_only_while_it_lasts() {
    let mut ails = Ailments::default();
    ails.catch(Ailment::Venom, 1.0, 40);
    ails.step();
    assert_eq!(ails.sway(1.0), 0.0);
    ails.catch(Ailment::Daze, 0.0, 40);
    let turns: Vec<f64> = (0..30)
        .map(|_| {
            ails.step();
            ails.sway(0.0)
        })
        .collect();
    assert!(turns.iter().any(|turn| *turn > 0.4) && turns.iter().any(|turn| *turn < -0.4));
    assert!(ails.clear() && !ails.clear());
    assert_eq!(ails.sway(1.0), 0.0);
}

#[test]
fn a_cure_takes_one_and_leaves_the_others() {
    let mut ails = Ailments::default();
    ails.catch(Ailment::Burn, 1.0, 40);
    ails.catch(Ailment::Venom, 1.0, 40);
    ails.cure(Ailment::Burn);
    assert!(!ails.has(Ailment::Burn) && ails.has(Ailment::Venom));
}

#[test]
fn every_ailment_has_its_own_piece() {
    let keys: std::collections::HashSet<_> = AILMENTS.iter().map(|one| one.key()).collect();
    assert_eq!(keys.len(), AILMENTS.len());
}
