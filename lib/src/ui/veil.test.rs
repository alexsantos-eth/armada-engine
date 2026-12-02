use super::{VEIL_BLUR_PX, Veil};

#[test]
fn a_screen_with_nothing_to_download_is_gone() {
    let veil = Veil::new(false);
    assert!(!veil.active());
    assert_eq!(veil.blur(), 0.0);
}

#[test]
fn the_screen_holds_while_the_download_runs() {
    let mut veil = Veil::new(true);
    for _ in 0..200 {
        veil.advance(Some(0.5), 16.0);
    }
    assert!(veil.active());
    assert_eq!(veil.share(), 0.5);
    assert_eq!(veil.blur(), VEIL_BLUR_PX);
    assert_eq!(veil.alpha(), 1.0);
}

#[test]
fn the_blur_clears_gradually_once_the_download_ends() {
    let mut veil = Veil::new(true);
    veil.advance(None, 16.0);
    assert!(veil.blur() > 0.0 && veil.blur() < VEIL_BLUR_PX);
    for _ in 0..100 {
        veil.advance(None, 16.0);
    }
    assert!(!veil.active());
    assert_eq!(veil.blur(), 0.0);
}

#[test]
fn the_bar_ends_full_while_the_screen_leaves() {
    let mut veil = Veil::new(true);
    veil.advance(Some(0.2), 16.0);
    veil.advance(None, 16.0);
    assert_eq!(veil.share(), 1.0);
}
