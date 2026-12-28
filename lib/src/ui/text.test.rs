//! Tests for how a text is broken into lines.

use super::*;

/// Letters half as wide as they are tall.
fn measure(line: &str, size: f32) -> f32 {
    line.chars().count() as f32 * size * 0.5
}

#[test]
fn a_message_wraps_into_lines_that_fit_the_column() {
    let measure = |text: &str| text.chars().count() as f32 * 10.0;
    let lines = wrap_lines("Convenciendo al ciervo de que no muerdes", 200.0, measure);
    assert!(lines.len() > 1);
    for line in &lines {
        assert!(measure(line) <= 200.0, "{line} is too wide");
    }
    assert_eq!(lines.join(" "), "Convenciendo al ciervo de que no muerdes");
}

#[test]
fn a_word_wider_than_the_column_stands_alone_and_nothing_is_lost() {
    let measure = |text: &str| text.chars().count() as f32 * 10.0;
    let lines = wrap_lines("a extraordinariamente b", 80.0, measure);
    assert_eq!(lines, ["a", "extraordinariamente", "b"]);
    assert!(wrap_lines("   ", 80.0, measure).is_empty());
}

#[test]
fn a_long_text_takes_more_lines_before_smaller_letters() {
    let text = "Una más gira a tu alrededor y quema lo que toca";
    let block = fitted(text, 17.0, (260.0, 40.0), measure);
    assert_eq!((block.lines.len(), block.size), (2, 17.0));
    assert!(block.height() <= 40.0);
    let short = fitted("Tus golpes", 17.0, (260.0, 40.0), measure);
    assert_eq!((short.lines.len(), short.size), (1, 17.0));
}

#[test]
fn letters_shrink_only_when_the_lines_do_not_fit() {
    let text = "Una más gira a tu alrededor y quema lo que toca";
    let low = fitted(text, 17.0, (260.0, 20.0), measure);
    assert!(low.size < 17.0 && low.size >= 17.0 * SHRINKS);
    let wide = fitted("extraordinariamente", 20.0, (150.0, 60.0), measure);
    assert_eq!(wide.lines.len(), 1);
    assert!(measure(&wide.lines[0], wide.size) <= 150.0);
}
