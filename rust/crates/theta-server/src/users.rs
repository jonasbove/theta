//! A person, as the API names them. Ported from
//! `backend/src/modules/users/display-name.ts`.
//!
//! NOT PORTED: `localDisplayName` and `localStoredName`, the same label in
//! the reader's own language for mail and push. They come with the first
//! slice that writes either.

use crate::avatar::{Avatar, avatar};
use crate::groups::js_trim;
use crate::locale::{Locale, Localized};
use crate::messages::shared::SharedMessage;
use serde::Serialize;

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

/// `UserSummary` on the wire (`userSummary` in
/// `backend/src/modules/users/serialize.ts`): who someone is wherever a
/// person is embedded in something else.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct UserSummary {
    pub id: i64,
    /// [`display_name`]: never empty.
    pub name: String,
    pub avatar: Avatar,
    #[serde(rename = "isBot")]
    pub is_bot: bool,
}

impl UserSummary {
    /// `userSummary`. `is_bot` is required, as there: a default would let a
    /// new caller mislabel a bot as a person by omission.
    pub fn new(id: i64, name: Option<&str>, avatar_upload_id: Option<i64>, is_bot: bool) -> Self {
        let label = display_name(id, name);
        Self {
            id,
            avatar: avatar(&label, avatar_upload_id),
            name: label,
            is_bot,
        }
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
