//! Text for Util::localizeStrings. The game asks the server for these
//! (they are not in the game files). This is the project's own wording.
//! Unknown ids fall back to a readable form of the id itself, so a menu
//! never shows a raw SDB_* id.

pub fn localize(id: &str) -> String {
    let known = match id {
        "SDB_CONTINUE" => "Continue",
        "SDB_BACK" => "Back",
        "SDB_EMAIL_ADD" => "Add Email",
        "SDB_INFO_SHARING" => "Information Sharing",
        "SDB_ORIGIN_ACCT_WELCOME_BACK_HEADER" => "Welcome Back",
        "SDB_ORIGIN_ACCT_WELCOME_BACK_BODY" => {
            "You are signed in to the FUT 13 Revival local server. Your club and progress are stored on this PC."
        }
        "SDB_ORIGIN_ACCT_UPDATE_EMAIL_PASS" => "Update Email / Password",
        "SDB_ORIGIN_ACCT_OPTIN_HEADER" => "Communication Preferences",
        "SDB_ORIGIN_ACCT_OPTIN_BODY" => {
            "This local server never sends email. These options are kept for compatibility and have no effect."
        }
        "SDB_ORIGIN_ACCT_SIGNUP_FOR_EA_INFO" => "Receive news (no effect on the local server)",
        "SDB_ORIGIN_ACCT_SIGNUP_FOR_ORIGIN_INFO" => "Receive platform news (no effect on the local server)",
        "SDB_ORIGIN_ACCT_SIGNUP_FOR_PARTNER_INFO" => "Receive partner offers (no effect on the local server)",
        "SDB_ORIGIN_ACCOUNT_CREATION_SUCCESS" => "Your account is ready.",
        "SDB_ORIGIN_ACCT_INFO_TO_SHARE" => "No information is shared. Everything stays on this PC.",
        _ => "",
    };
    if !known.is_empty() {
        return known.to_string();
    }
    readable(id)
}

/// "SDB_ORIGIN_ACCT_SOMETHING_HEADER" -> "Something Header"
fn readable(id: &str) -> String {
    let skip = ["SDB", "ORIGIN", "ACCT", "ACCOUNT"];
    let words: Vec<String> = id
        .split('_')
        .filter(|w| !w.is_empty() && !skip.contains(w))
        .map(|w| {
            let lower = w.to_ascii_lowercase();
            let mut c = lower.chars();
            match c.next() {
                Some(f) => f.to_ascii_uppercase().to_string() + c.as_str(),
                None => String::new(),
            }
        })
        .collect();
    if words.is_empty() { id.to_string() } else { words.join(" ") }
}

#[cfg(test)]
mod tests {
    #[test]
    fn readable_fallback() {
        assert_eq!(super::localize("SDB_CONTINUE"), "Continue");
        assert_eq!(super::localize("SDB_ORIGIN_ACCT_SOME_NEW_THING"), "Some New Thing");
    }
}
