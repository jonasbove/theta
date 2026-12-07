//! Sentences more than one area of the API answers with. Ported from
//! `backend/src/messages/shared.ts`.

use crate::locale::{Locale, Localized};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedMessage {
    FileNotFoundOrNotOwned,
    FileNotOwned,
    FieldReadOnly,
    NoAccessToGroup,
    ChooseEmoji,
    EmojiNoColons,
    CommentEmpty,
    /// An anonymous author. The Danish is also the stored word.
    Anonymous,
    /// A person with no name. The Danish is also `displayName()`'s API label.
    UnnamedUser {
        id: i64,
    },
}

impl SharedMessage {
    /// Every key of the original's table.
    pub const KEYS: [&'static str; 9] = [
        "fileNotFoundOrNotOwned",
        "fileNotOwned",
        "fieldReadOnly",
        "noAccessToGroup",
        "chooseEmoji",
        "emojiNoColons",
        "commentEmpty",
        "anonymous",
        "unnamedUser",
    ];

    /// The key in the original's table.
    pub fn key(self) -> &'static str {
        match self {
            Self::FileNotFoundOrNotOwned => "fileNotFoundOrNotOwned",
            Self::FileNotOwned => "fileNotOwned",
            Self::FieldReadOnly => "fieldReadOnly",
            Self::NoAccessToGroup => "noAccessToGroup",
            Self::ChooseEmoji => "chooseEmoji",
            Self::EmojiNoColons => "emojiNoColons",
            Self::CommentEmpty => "commentEmpty",
            Self::Anonymous => "anonymous",
            Self::UnnamedUser { .. } => "unnamedUser",
        }
    }
}

impl Localized for SharedMessage {
    fn render(&self, locale: Locale) -> String {
        let plain = |sides: [&'static str; 3]| locale.pick(sides).to_owned();
        match *self {
            Self::FileNotFoundOrNotOwned => plain([
                "Filen findes ikke eller tilhører en anden bruger.",
                "The file doesn't exist or belongs to another user.",
                "Fili nassaassanngilaq imaluunniit atuisup allap pigaa.",
            ]),
            Self::FileNotOwned => plain([
                "Filen tilhører en anden bruger.",
                "The file belongs to another user.",
                "Fili atuisup allap pigaa.",
            ]),
            Self::FieldReadOnly => plain([
                "Feltet kan ikke ændres.",
                "This field can't be changed.",
                "Immersugassaq allanngortinneqarsinnaanngilaq.",
            ]),
            Self::NoAccessToGroup => plain([
                "Du har ikke adgang til denne gruppe.",
                "You don't have access to this group.",
                "Eqimattaq una iserfigisinnaanngilat.",
            ]),
            Self::ChooseEmoji => plain(["Vælg en emoji", "Choose an emoji", "Emojimik toqqaagit"]),
            Self::EmojiNoColons => plain([
                "Skriv emoji-navnet uden koloner, fx smil i stedet for :smil:",
                "Write the emoji name without colons, e.g. smile instead of :smile:",
                "Emojip atia imaattuuteqanngitsoq allaguk, ass. :smil: -tut allannagu allaguk smil",
            ]),
            Self::CommentEmpty => plain([
                "Kommentaren er tom.",
                "The comment is empty.",
                "Oqaaseqaat imaqanngilaq.",
            ]),
            Self::Anonymous => plain(["Anonym", "Anonymous", "Ateqanngitsoq"]),
            Self::UnnamedUser { id } => match locale {
                Locale::Da => format!("Bruger {id}"),
                Locale::En => format!("User {id}"),
                Locale::Kl => format!("Atuisoq {id}"),
            },
        }
    }
}
