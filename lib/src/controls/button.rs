use iso_engine::input::Button;

/// What is printed on `button`, its words in the player's language.
pub(crate) fn label_of(button: Button) -> String {
    button.label_with(|word| iso::i18n::tr(&format!("controls.key.{word}")))
}

#[cfg(test)]
#[path = "button.test.rs"]
mod tests;
