//! Tests for the day dial's names and proportions.

use super::*;
use iso::time::PHASES;

#[test]
fn every_phase_has_a_name_in_both_languages() {
    for phase in PHASES {
        let key = phase_key(phase);
        for lang in iso::i18n::Lang::ALL {
            assert_ne!(iso::i18n::tr_in(lang, key), key, "{lang:?} {key}");
        }
    }
}

#[test]
fn the_body_rides_inside_the_sky() {
    const {
        assert!(ORBIT_SHARE + BODY_SHARE / 2.0 < WINDOW_SHARE / 2.0);
        assert!(WINDOW_SHARE <= 1.0 && BODY_SHARE > 0.0);
    }
}
