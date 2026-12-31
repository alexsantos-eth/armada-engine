use macroquad::prelude::{screen_height, screen_width};

use crate::game::state::Game;
use crate::save::{CloudStatus, cloud_login, cloud_status, load_note, store_note};
use crate::ui::{SignInChoice, SignInPicker};

/// The note that remembers the dialog was shown, so it comes up once.
const ASKED_NOTE: &str = "iso_signin_asked";

impl Game {
    /// Opens the dialog that offers to sign in with Google, once, when the save is online but anonymous.
    pub(crate) fn offer_sign_in(&mut self) {
        let asked = load_note(ASKED_NOTE).is_some();
        if self.persists && !asked && cloud_status() == CloudStatus::Anonymous {
            store_note(ASKED_NOTE, "1");
            self.sign_in = Some(SignInPicker::default());
        }
    }

    /// Reads the dialog's buttons: Google writes the save and leaves for the sign-in, the other closes it.
    pub(crate) fn update_sign_in(&mut self) {
        let Some(picker) = self.sign_in.as_mut() else {
            return;
        };
        match picker.read(screen_width(), screen_height()) {
            Some(SignInChoice::Google) => {
                self.sign_in = None;
                if self.persists {
                    self.write_save();
                }
                cloud_login();
            }
            Some(SignInChoice::Later) => self.sign_in = None,
            None => {}
        }
    }
}
