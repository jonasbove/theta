//! A person, as the API names them. Ported from
//! `backend/src/modules/users/display-name.ts`.
//!
//! NOT PORTED: `localDisplayName` and `localStoredName`, the same label in
//! the reader's own language for mail and push. They come with the first
//! slice that writes either.

use crate::groups::js_trim;
use crate::locale::{Locale, Localized};
use crate::messages::shared::SharedMessage;

/// `displayName`: the one place a person's label is decided (ruling O-21).
/// The stored name, trimmed; a missing or blank one is `Bruger {id}`. That
/// label is Danish for every reader: it is what the API calls the person,
/// not a sentence written for one viewer.
pub fn display_name(id: i64, name: Option<&str>) -> String {
    match name.map(js_trim).filter(|trimmed| !trimmed.is_empty()) {
        Some(trimmed) => trimmed.to_owned(),
        None => SharedMessage::UnnamedUser { id }.render(Locale::Da),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_person_always_has_a_label() {
        assert_eq!(display_name(7, Some("  Mette Jensen ")), "Mette Jensen");
        assert_eq!(display_name(7, None), "Bruger 7");
        assert_eq!(display_name(7, Some("")), "Bruger 7");
        assert_eq!(display_name(7, Some(" \u{a0}\t")), "Bruger 7");
    }
}
