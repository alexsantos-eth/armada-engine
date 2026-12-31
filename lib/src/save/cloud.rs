#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn iso_cloud_status() -> i32;
    fn iso_cloud_login();
    fn iso_cloud_logout();
}

use super::persistence::load_note;

/// The note where the page leaves the email of the linked account.
const EMAIL_NOTE: &str = "iso_cloud_email";

/// How the online save of this run stands.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "read by the wasm build")
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudStatus {
    /// There is no online save: a native run, or a page without the Supabase settings.
    Off,
    /// The save is online under an anonymous account that a device change would lose.
    Anonymous,
    /// The save is online under the player's own account.
    Linked,
}

/// Reads the page's status code: `1` is anonymous, `2` is linked and anything else is off.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "read by the wasm build")
)]
pub fn status_of(code: i32) -> CloudStatus {
    match code {
        1 => CloudStatus::Anonymous,
        2 => CloudStatus::Linked,
        _ => CloudStatus::Off,
    }
}

/// How the online save of this run stands now.
pub fn cloud_status() -> CloudStatus {
    #[cfg(target_arch = "wasm32")]
    {
        status_of(unsafe { iso_cloud_status() })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        CloudStatus::Off
    }
}

/// Sends the player to Google to link their account; the page leaves, so the save must be written first.
pub fn cloud_login() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_cloud_login() }
    }
}

/// Signs the player out: the page forgets the account and the local save, and starts again as a guest.
pub fn cloud_logout() {
    #[cfg(target_arch = "wasm32")]
    {
        unsafe { iso_cloud_logout() }
    }
}

/// The email of the Google account the save is linked to, while there is one.
pub fn cloud_email() -> Option<String> {
    load_note(EMAIL_NOTE).filter(|email| !email.trim().is_empty())
}

#[cfg(test)]
#[path = "cloud.test.rs"]
mod tests;
