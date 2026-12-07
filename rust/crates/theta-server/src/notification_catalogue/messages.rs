//! The wording: every sentence the renderer can say, in Danish, English and
//! Greenlandic. Ported from `backend/src/messages/notifications.ts`, with the
//! two labels of `backend/src/messages/shared.ts` a stored name can be and the
//! Greenlandic case endings of `backend/src/lib/i18n.ts` (`klCase`).
//!
//! One function per message, named as the original names it. Danish is the
//! source. A message on the original's `klPending` list (Greenlandic nobody
//! has reviewed yet) goes out in DANISH to a Greenlandic reader, whatever the
//! original's `kl` block holds for it: those are the arms that read
//! `Da | Kl`. The parts are still joined in Greenlandic (`and`, `and_others`
//! are reviewed), so such a sentence can read "Ada aamma Bo reagerede på dit
//! opslag", as it does in the original.
//!
//! In the original a `group ? … : …` treats an empty name as no name, and a
//! `group ?? "gruppen"` keeps it. Both are spelled out here: [`full`] is the
//! first, `unwrap_or` the second.

use crate::locale::Locale::{self, Da, En, Kl};

/// A value JavaScript calls truthy: there, and not the empty string.
fn full(value: Option<&str>) -> Option<&str> {
    value.filter(|v| !v.is_empty())
}

// --- the labels the server wrote itself (messages/shared.ts) -----------------

/// What an anonymous author is called. The Danish is also the stored word.
pub(super) fn anonymous(l: Locale) -> &'static str {
    match l {
        Da => "Anonym",
        En => "Anonymous",
        Kl => "Ateqanngitsoq",
    }
}

/// A person with no name. The Danish is also the label the API stores.
pub(super) fn unnamed_user(l: Locale, id: &str) -> String {
    match l {
        Da => format!("Bruger {id}"),
        En => format!("User {id}"),
        Kl => format!("Atuisoq {id}"),
    }
}

// --- Greenlandic grammar (lib/i18n.ts, messages/notifications.ts) ------------

/// `0`-`19` as read aloud in Danish: does the word end in a vowel?
const DA_NUM_VOWEL: &[u8; 20] = b"ccvvvcccvvvvcccccccc";
/// `20`-`90`: tyve, tredive, fyrre, halvtreds, tres, halvfjerds, firs, halvfems.
const DA_TENS_VOWEL: &[u8; 10] = b"  vvvccccc";

/// `readsWithVowel`, on the double JavaScript reads the digits as.
fn reads_with_vowel(n: f64) -> bool {
    let r = n % 100.0;
    if n >= 100.0 && r == 0.0 {
        return n % 1000.0 != 0.0; // hundrede, but tusind
    }
    // `r` is a whole number from 0 to 99, or NaN for a number too long to hold.
    if r < 20.0 {
        DA_NUM_VOWEL[r as usize] == b'v'
    } else if r < 100.0 {
        DA_TENS_VOWEL[(r / 10.0) as usize] == b'v'
    } else {
        false
    }
}

/// How many bytes at the end of `name` are tags: what `/(?:<[^>]*>)+$/`
/// matches, a run of `<…>` pieces reaching the end, taken from as far left as
/// such a run can start.
fn trailing_tags(name: &str) -> usize {
    let bytes = name.as_bytes();
    let mut start = bytes.len();
    // Each pass takes one more `<…>` piece that ends where the run now starts.
    while start > 0 && bytes[start - 1] == b'>' {
        // A piece holds no `>` of its own, so it opens after the `>` before it.
        let after_previous = bytes[..start - 1]
            .iter()
            .rposition(|b| *b == b'>')
            .map_or(0, |i| i + 1);
        let Some(open) = bytes[after_previous..start - 1]
            .iter()
            .position(|b| *b == b'<')
        else {
            break;
        };
        start = after_previous + open;
        // Only a piece that opens right after a `>` can have another before it.
        if open != 0 || after_previous == 0 {
            break;
        }
    }
    bytes.len() - start
}

/// `klCase`: a Greenlandic case ending on a name, with the vowel class
/// decided by its last letter (y, æ, ø, å count as vowels), looking past a
/// closing tag; a name ending in a number goes by how the number is read in
/// Danish.
fn kl_case(name: &str, after_vowel: &str, after_consonant: &str) -> String {
    let text = &name[..name.len() - trailing_tags(name)];
    let digits = text.len() - text.bytes().rev().take_while(u8::is_ascii_digit).count();
    let vowel = if digits < text.len() {
        // A run of digits always parses; one too long to hold is infinite.
        reads_with_vowel(text[digits..].parse().unwrap_or(f64::INFINITY))
    } else {
        text.chars().next_back().is_some_and(|c| {
            matches!(
                c,
                'a' | 'e'
                    | 'i'
                    | 'o'
                    | 'u'
                    | 'y'
                    | 'æ'
                    | 'ø'
                    | 'å'
                    | 'A'
                    | 'E'
                    | 'I'
                    | 'O'
                    | 'U'
                    | 'Y'
                    | 'Æ'
                    | 'Ø'
                    | 'Å'
            )
        })
    };
    format!(
        "{name}{}",
        if vowel { after_vowel } else { after_consonant }
    )
}

fn kl_in(name: &str) -> String {
    kl_case(name, "-mi", "-imi")
}
fn kl_to(name: &str) -> String {
    kl_case(name, "-mut", "-imut")
}
fn kl_of(name: &str) -> String {
    kl_case(name, "-p", "-ip")
}
/// A Greenlandic verb agrees in number with its subject. A list of actors is
/// always joined by `aamma`, so that word is the plural marker.
fn kl_verb<'a>(actors: &str, one: &'a str, many: &'a str) -> &'a str {
    if actors.contains(" aamma ") {
        many
    } else {
        one
    }
}
/// The subject of a transitive verb: one name takes the relative case, a list
/// stays unmarked.
fn kl_erg(actors: &str) -> String {
    if actors.contains(" aamma ") {
        actors.to_owned()
    } else {
        kl_of(actors)
    }
}
/// A case ending on an event title, outside its «quotes».
fn kl_title(title: &str, after_vowel: &str, after_consonant: &str) -> String {
    let cased = kl_case(title, after_vowel, after_consonant);
    format!("«{title}»{}", &cased[title.len()..])
}
fn kl_title_in(title: &str) -> String {
    kl_title(title, "-mi", "-imi")
}

// --- the sentences -----------------------------------------------------------

pub(super) fn somebody(l: Locale) -> &'static str {
    match l {
        Da => "Nogen",
        En => "Someone",
        Kl => "Arlaat",
    }
}

/// "Anne, Bo og 3 andre".
pub(super) fn and_others(l: Locale, names: &str, n: i64) -> String {
    match l {
        Da => format!("{names} og {n} {}", if n == 1 { "anden" } else { "andre" }),
        En => format!(
            "{names} and {n} {}",
            if n == 1 { "other" } else { "others" }
        ),
        Kl if n == 1 => format!("{names} aamma alla 1"),
        Kl => format!("{names} aamma allat {n}"),
    }
}

/// "Anne, Bo og Cy".
pub(super) fn and(l: Locale, names: &str, last: &str) -> String {
    match l {
        Da => format!("{names} og {last}"),
        En => format!("{names} and {last}"),
        Kl => format!("{names} aamma {last}"),
    }
}

pub(super) fn reaction(l: Locale, actors: &str, on_comment: bool, emoji: Option<&str>) -> String {
    match l {
        Da | Kl => {
            let target = if on_comment {
                "din kommentar"
            } else {
                "dit opslag"
            };
            match full(emoji) {
                Some(emoji) => format!("{actors} reagerede med {emoji} på {target}"),
                None => format!("{actors} reagerede på {target}"),
            }
        }
        En => {
            let target = if on_comment { "comment" } else { "post" };
            match full(emoji) {
                Some(emoji) => format!("{actors} reacted {emoji} to your {target}"),
                None => format!("{actors} reacted to your {target}"),
            }
        }
    }
}

pub(super) fn membership_approved(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Du er blevet godkendt i {group}"),
        (Da, None) => "Du er blevet godkendt i gruppen".to_owned(),
        (En, Some(group)) => format!("You've been accepted into {group}"),
        (En, None) => "You've been accepted into the group".to_owned(),
        (Kl, Some(group)) => format!("{} akuerineqarputit", kl_in(group)),
        (Kl, None) => "Eqimattami akuerineqarputit".to_owned(),
    }
}

/// `until` is already formatted ("22. oktober kl. 11.26").
pub(super) fn membership_suspended(
    l: Locale,
    group: Option<&str>,
    until: Option<&str>,
    reason: Option<&str>,
) -> String {
    let (lead, group, until_word, reason_word) = match l {
        Da | Kl => (
            "Du er suspenderet fra at skrive i",
            group.unwrap_or("gruppen"),
            "indtil",
            "Begrundelse",
        ),
        En => (
            "You're suspended from posting in",
            group.unwrap_or("the group"),
            "until",
            "Reason",
        ),
    };
    let mut out = format!("{lead} {group}");
    if let Some(until) = full(until) {
        out.push_str(&format!(" {until_word} {until}"));
    }
    if let Some(reason) = full(reason) {
        out.push_str(&format!(". {reason_word}: {reason}"));
    }
    out
}

pub(super) fn membership_suspension_ended(l: Locale, group: Option<&str>) -> String {
    match l {
        Da | Kl => format!("Du kan skrive i {} igen", group.unwrap_or("gruppen")),
        En => format!("You can post in {} again", group.unwrap_or("the group")),
    }
}

pub(super) fn membership_suspension_ended_rejoin(l: Locale, group: Option<&str>) -> String {
    match l {
        Da | Kl => format!("Du kan blive medlem af {} igen", group.unwrap_or("gruppen")),
        En => format!("You can join {} again", group.unwrap_or("the group")),
    }
}

pub(super) fn group_report_resolved(l: Locale, group: Option<&str>) -> String {
    match l {
        Da | Kl => format!(
            "Thetas team har set på din anmeldelse af {}",
            group.unwrap_or("gruppen")
        ),
        En => format!(
            "Theta's team has looked at your report of {}",
            group.unwrap_or("the group")
        ),
    }
}

/// The tail both removal sentences share: where, why, and the staff's note.
fn removal_tail(l: Locale, group: Option<&str>, category: &str, note: Option<&str>) -> String {
    let (in_word, reason_word, note_word) = match l {
        Da | Kl => ("i", "Årsag", "Note fra Theta"),
        En => ("in", "Reason", "Note from Theta"),
    };
    let mut out = String::new();
    if let Some(group) = full(group) {
        out.push_str(&format!(" {in_word} {group}"));
    }
    out.push_str(&format!(". {reason_word}: {category}"));
    if let Some(note) = full(note) {
        out.push_str(&format!(". {note_word}: {note}"));
    }
    out
}

/// To the author. `removal` is "hidden" or "deleted".
pub(super) fn content_removed_by_theta(
    l: Locale,
    is_comment: bool,
    removal: &str,
    group: Option<&str>,
    category: &str,
    note: Option<&str>,
) -> String {
    let deleted = removal == "deleted";
    let head = match l {
        Da | Kl => format!(
            "Theta har {} {}",
            if deleted { "slettet" } else { "skjult" },
            if is_comment {
                "din kommentar"
            } else {
                "dit opslag"
            }
        ),
        En => format!(
            "Theta has {} {}",
            if deleted { "deleted" } else { "hidden" },
            if is_comment {
                "your comment"
            } else {
                "your post"
            }
        ),
    };
    head + &removal_tail(l, group, category, note)
}

/// To the group's admins and moderators.
pub(super) fn group_content_removed_by_theta(
    l: Locale,
    author: &str,
    is_comment: bool,
    removal: &str,
    group: Option<&str>,
    category: &str,
    note: Option<&str>,
) -> String {
    let deleted = removal == "deleted";
    let head = match l {
        Da | Kl => format!(
            "Theta har {} {} af {author}",
            if deleted { "slettet" } else { "skjult" },
            if is_comment {
                "en kommentar"
            } else {
                "et opslag"
            }
        ),
        En => format!(
            "Theta has {} {} by {author}",
            if deleted { "deleted" } else { "hidden" },
            if is_comment { "a comment" } else { "a post" }
        ),
    };
    head + &removal_tail(l, group, category, note)
}

pub(super) fn content_report_removed(l: Locale, is_comment: bool, group: Option<&str>) -> String {
    let (mut out, in_word) = match l {
        Da | Kl => (
            format!(
                "Theta har fjernet {}, du anmeldte",
                if is_comment {
                    "den kommentar"
                } else {
                    "det opslag"
                }
            ),
            "i",
        ),
        En => (
            format!(
                "Theta has removed the {} you reported",
                if is_comment { "comment" } else { "post" }
            ),
            "in",
        ),
    };
    if let Some(group) = full(group) {
        out.push_str(&format!(" {in_word} {group}"));
    }
    out
}

pub(super) fn content_report_dismissed(l: Locale, is_comment: bool, group: Option<&str>) -> String {
    let (mut out, in_word, tail) = match l {
        Da | Kl => (
            format!(
                "Theta har set på din anmeldelse af {}",
                if is_comment {
                    "en kommentar"
                } else {
                    "et opslag"
                }
            ),
            "i",
            " og fjerner det ikke. Bryder det gruppens regler, kan du anmelde det til gruppens admins",
        ),
        En => (
            format!(
                "Theta has looked at your report of {}",
                if is_comment { "a comment" } else { "a post" }
            ),
            "in",
            " and is not removing it. If it breaks the group's rules, you can report it to the group's admins",
        ),
    };
    if let Some(group) = full(group) {
        out.push_str(&format!(" {in_word} {group}"));
    }
    out + tail
}

/// The report form's own names for the six categories; any other category is
/// shown as stored.
pub(super) fn illegal_category(l: Locale, category: &str) -> &str {
    match (l, category) {
        (Da | Kl, "threats") => "Trusler eller vold",
        (Da | Kl, "hate_speech") => "Hadtale",
        (Da | Kl, "child_sexual_material") => "Seksuelt materiale med børn",
        (Da | Kl, "intimate_images") => "Deling af intime billeder uden samtykke",
        (Da | Kl, "fraud") => "Svindel",
        (Da | Kl, "other") => "Andet ulovligt",
        (En, "threats") => "Threats or violence",
        (En, "hate_speech") => "Hate speech",
        (En, "child_sexual_material") => "Sexual material involving children",
        (En, "intimate_images") => "Sharing intimate images without consent",
        (En, "fraud") => "Fraud",
        (En, "other") => "Other illegal content",
        _ => category,
    }
}

/// The app's own sentence, under its name. The same in every language.
pub(super) fn app_notification(app: &str, text: &str) -> String {
    format!("{app}: {text}")
}

pub(super) fn membership_request(l: Locale, actor: &str, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("{actor} anmoder om at deltage i {group}"),
        (Da, None) => format!("{actor} anmoder om at deltage i gruppen"),
        (En, Some(group)) => format!("{actor} is asking to join {group}"),
        (En, None) => format!("{actor} is asking to join the group"),
        (Kl, Some(group)) => format!(
            "{actor} {} ilaasortanngorniarluni qinnuteqarpoq",
            kl_in(group)
        ),
        (Kl, None) => format!("{actor} eqimattami ilaasortanngorniarluni qinnuteqarpoq"),
    }
}

pub(super) fn group_mention(l: Locale, actors: &str, topic: Option<&str>) -> String {
    match (l, full(topic)) {
        (Da, Some(topic)) => format!("{actors} nævnte dig i {topic}"),
        (Da, None) => format!("{actors} nævnte dig"),
        (En, Some(topic)) => format!("{actors} mentioned you in {topic}"),
        (En, None) => format!("{actors} mentioned you"),
        (Kl, topic) => {
            let verb = kl_verb(actors, "taavaatit", "taavaatsit");
            match topic {
                Some(topic) => format!("{} {} {verb}", kl_erg(actors), kl_in(topic)),
                None => format!("{} {verb}", kl_erg(actors)),
            }
        }
    }
}

pub(super) fn reply_to_comment(l: Locale, actors: &str) -> String {
    match l {
        Da => format!("{actors} svarede på din kommentar"),
        En => format!("{actors} replied to your comment"),
        Kl => format!(
            "{} oqaaseqaatit {}",
            kl_erg(actors),
            kl_verb(actors, "akivaa", "akivaat")
        ),
    }
}

pub(super) fn comment_on_post(l: Locale, actors: &str) -> String {
    match l {
        Da => format!("{actors} kommenterede dit opslag"),
        En => format!("{actors} commented on your post"),
        Kl => format!(
            "{} illit ilanngussat {}",
            kl_erg(actors),
            kl_verb(actors, "oqaaseqarfigaa", "oqaaseqarfigaat")
        ),
    }
}

/// A bundled row: comments on the post and replies to comments, together.
pub(super) fn reply_summary(l: Locale, actors: &str, on_post: i64, on_comment: i64) -> String {
    let (commented, replied_one, replied_many, joiner) = match l {
        Da => (
            "kommenterede dit opslag",
            "svarede på din kommentar",
            "svarede på dine kommentarer",
            " og ",
        ),
        En => (
            "commented on your post",
            "replied to your comment",
            "replied to your comments",
            " and ",
        ),
        Kl => {
            let commented = kl_verb(actors, "oqaaseqarpoq", "oqaaseqarput");
            let replied = kl_verb(actors, "akivoq", "akipput");
            return if on_post > 0 && on_comment > 0 {
                format!("{actors} illit allagarsiussannut {commented} oqaaseqaatinnullu {replied}")
            } else if on_post > 0 {
                format!("{actors} illit allagarsiussannut {commented}")
            } else {
                format!("{actors} illit oqaaseqaatinnut {replied}")
            };
        }
    };
    let mut halves = Vec::new();
    if on_post > 0 {
        halves.push(commented);
    }
    if on_comment > 0 {
        halves.push(if on_comment > 1 {
            replied_many
        } else {
            replied_one
        });
    }
    format!("{actors} {}", halves.join(joiner))
}

pub(super) fn co_comment(l: Locale, actors: &str) -> String {
    match l {
        Da => format!("{actors} kommenterede også et opslag du har kommenteret på"),
        En => format!("{actors} also commented on a post you've commented on"),
        Kl => format!(
            "{} allagaq oqaaseqarfigisat aamma {}",
            kl_erg(actors),
            kl_verb(actors, "oqaaseqarfigaa", "oqaaseqarfigaat")
        ),
    }
}

pub(super) fn post_created(l: Locale, actor: &str, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("{actor} skrev et nyt opslag i {group}"),
        (Da, None) => format!("{actor} skrev et nyt opslag"),
        (En, Some(group)) => format!("{actor} wrote a new post in {group}"),
        (En, None) => format!("{actor} wrote a new post"),
        (Kl, Some(group)) => format!("{actor} {} nutaamik ilanngussisimavoq", kl_in(group)),
        (Kl, None) => format!("{actor} nutaamik ilanngussisimavoq"),
    }
}

/// A post shared in the group chat by hand, named by the sharer.
pub(super) fn post_shared(l: Locale, actor: &str, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da | Kl, Some(group)) => format!("{actor} delte et opslag i {group}"),
        (Da | Kl, None) => format!("{actor} delte et opslag"),
        (En, Some(group)) => format!("{actor} shared a post in {group}"),
        (En, None) => format!("{actor} shared a post"),
    }
}

pub(super) fn group_comment(l: Locale, actors: &str, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("{actors} kommenterede i {group}"),
        (Da, None) => format!("{actors} kommenterede et opslag"),
        (En, Some(group)) => format!("{actors} commented in {group}"),
        (En, None) => format!("{actors} commented on a post"),
        (Kl, Some(group)) => format!(
            "{actors} {} {}",
            kl_in(group),
            kl_verb(actors, "oqaaseqarpoq", "oqaaseqarput")
        ),
        (Kl, None) => format!(
            "{actors} ilanngussamut {}",
            kl_verb(actors, "oqaaseqaateqarpoq", "oqaaseqaateqarput")
        ),
    }
}

pub(super) fn invite_accepted(l: Locale, actor: &str) -> String {
    match l {
        Da => format!("{actor} har accepteret din invitation"),
        En => format!("{actor} has accepted your invitation"),
        Kl => format!("{actor} qaaqqusissutinnut akuersivoq"),
    }
}

pub(super) fn invitee_joined(l: Locale, actor: &str) -> String {
    match l {
        Da => format!("{actor} kom på Theta via dit link"),
        En => format!("{actor} joined Theta through your link"),
        Kl => format!("{actor} linkitigut Theta-mut iserpoq"),
    }
}

pub(super) fn invitee_joined_grouped(l: Locale, actors: &str) -> String {
    match l {
        Da | Kl => format!("{actors} kom på Theta via dine invitationer"),
        En => format!("{actors} joined Theta through your invitations"),
    }
}

/// To a parent group's admins: a sub-group's invitation brought them in.
pub(super) fn joined_via_sub_group(
    l: Locale,
    actor: &str,
    group: Option<&str>,
    sub: Option<&str>,
) -> String {
    match l {
        Da | Kl => format!(
            "{actor} kom ind i {} via {}",
            group.unwrap_or("gruppen"),
            sub.unwrap_or("en undergruppe")
        ),
        En => format!(
            "{actor} joined {} through {}",
            group.unwrap_or("the group"),
            sub.unwrap_or("a sub-group")
        ),
    }
}

pub(super) fn joined_via_sub_group_grouped(l: Locale, actors: &str, group: Option<&str>) -> String {
    match l {
        Da | Kl => format!(
            "{actors} kom ind i {} via undergrupper",
            group.unwrap_or("gruppen")
        ),
        En => format!(
            "{actors} joined {} through sub-groups",
            group.unwrap_or("the group")
        ),
    }
}

pub(super) fn invite_received(l: Locale, actor: &str, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("{actor} har inviteret dig til {group}"),
        (Da, None) => format!("{actor} har inviteret dig til en gruppe"),
        (En, Some(group)) => format!("{actor} has invited you to {group}"),
        (En, None) => format!("{actor} has invited you to a group"),
        (Kl, Some(group)) => format!("{} {} qaaqquvaatit", kl_of(actor), kl_to(group)),
        (Kl, None) => format!("{} eqimattamut qaaqquvaatit", kl_of(actor)),
    }
}

/// The wordlist caught it, not a person.
pub(super) fn content_flagged_automatic(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Indhold fanget af ordlisten i {group}"),
        (Da, None) => "Indhold fanget af ordlisten".to_owned(),
        (En, Some(group)) => format!("Content caught by the word list in {group}"),
        (En, None) => "Content caught by the word list".to_owned(),
        (Kl, Some(group)) => format!(
            "{} oqaatsit allattorsimaffiannit imarisamik tigusineq",
            kl_in(group)
        ),
        (Kl, None) => "Imarisaq oqaatsit allattorsimaffianniittoq".to_owned(),
    }
}

pub(super) fn content_flagged(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Anmeldt indhold i {group}"),
        (Da, None) => "Anmeldt indhold".to_owned(),
        (En, Some(group)) => format!("Reported content in {group}"),
        (En, None) => "Reported content".to_owned(),
        (Kl, Some(group)) => format!("{} imarisaq nalunaarutigineqartoq", kl_in(group)),
        (Kl, None) => "Imarisaq nalunaarutigineqartoq".to_owned(),
    }
}

pub(super) fn pending_comment(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Ny kommentar venter på godkendelse i {group}"),
        (Da, None) => "Ny kommentar venter på godkendelse".to_owned(),
        (En, Some(group)) => format!("New comment awaiting approval in {group}"),
        (En, None) => "New comment awaiting approval".to_owned(),
        (Kl, Some(group)) => format!(
            "Oqaaseqaatip nutaap {} akuerineqarnissani utaqqivaa",
            kl_in(group)
        ),
        (Kl, None) => "Oqaaseqaat nutaaq akuerineqarnissamik utaqqivoq".to_owned(),
    }
}

pub(super) fn pending_post(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Nyt opslag venter på godkendelse i {group}"),
        (Da, None) => "Nyt opslag venter på godkendelse".to_owned(),
        (En, Some(group)) => format!("New post awaiting approval in {group}"),
        (En, None) => "New post awaiting approval".to_owned(),
        (Kl, Some(group)) => format!(
            "Ilanngussap nutaap {} akuerineqarnissani utaqqivaa",
            kl_case(group, "-mit", "-imit")
        ),
        (Kl, None) => "Allagarsiussap nutaap akuerineqarnissani utaqqivaa".to_owned(),
    }
}

pub(super) fn dm_report(l: Locale, group: Option<&str>) -> String {
    match (l, full(group)) {
        (Da, Some(group)) => format!("Spam-anmeldelse i {group}"),
        (Da, None) => "Spam-anmeldelse".to_owned(),
        (En, Some(group)) => format!("Spam report in {group}"),
        (En, None) => "Spam report".to_owned(),
        (Kl, Some(group)) => format!("{} spam-imik nalunaaruteqarneq", kl_in(group)),
        (Kl, None) => "Spam-imik nalunaaruteqarneq".to_owned(),
    }
}

/// A spam report's excerpt: who reported whom.
pub(super) fn dm_report_excerpt(l: Locale, reporter: &str, reported: &str) -> String {
    match l {
        Da => format!("{reporter} har anmeldt {reported}"),
        En => format!("{reporter} has reported {reported}"),
        Kl => format!("{} {reported} nalunaarutigaa", kl_of(reporter)),
    }
}

/// A moderation decision. `removal` is how it ended; `rule` is the rule it
/// cites (its position, as printed, and its title); `note` the moderator's
/// own words.
pub(super) fn post_rejected(
    l: Locale,
    is_comment: bool,
    removal: Option<&str>,
    rule: Option<(&str, &str)>,
    note: Option<&str>,
) -> String {
    let note = full(note);
    let pick = |hidden, deleted, rejected| match removal {
        Some("hidden") => hidden,
        Some("deleted") => deleted,
        _ => rejected,
    };
    match l {
        Da => {
            let subject = if is_comment {
                "Din kommentar"
            } else {
                "Dit opslag"
            };
            let verb = pick("er skjult", "er slettet", "blev afvist");
            match (rule, note) {
                (Some((position, title)), Some(note)) => {
                    format!(
                        "{subject} {verb} med henvisning til regel {position} ({title}): {note}"
                    )
                }
                (Some((position, title)), None) => {
                    format!("{subject} {verb} med henvisning til regel {position} ({title})")
                }
                (None, Some(note)) => format!("{subject} {verb}: {note}"),
                (None, None) => format!("{subject} {verb} af en moderator"),
            }
        }
        En => {
            let subject = if is_comment {
                "Your comment"
            } else {
                "Your post"
            };
            let verb = pick("has been hidden", "has been deleted", "was rejected");
            match (rule, note) {
                (Some((position, title)), Some(note)) => {
                    format!("{subject} {verb} under rule {position} ({title}): {note}")
                }
                (Some((position, title)), None) => {
                    format!("{subject} {verb} under rule {position} ({title})")
                }
                (None, Some(note)) => format!("{subject} {verb}: {note}"),
                (None, None) => format!("{subject} {verb} by a moderator"),
            }
        }
        Kl => {
            let subject = if is_comment {
                "Oqaaseqaatit"
            } else {
                "Ilanngussat"
            };
            let verb = pick("ersinngilaq", "peersimavoq", "itigartinneqarpoq");
            let cited = rule.map(|(position, title)| {
                format!("malittarisassaq {position} ({title}) innersuussutigalugu")
            });
            match (cited, note) {
                (Some(cited), Some(note)) => format!("{subject} {cited} {verb}: {note}"),
                (Some(cited), None) => format!("{subject} {cited} {verb}"),
                (None, Some(note)) => format!("{subject} {verb}: {note}"),
                (None, None) => format!("{subject} nakkutilliisumit {verb}"),
            }
        }
    }
}

pub(super) fn media_failed_message(l: Locale) -> &'static str {
    match l {
        Da => "Videoen i din besked kunne ikke behandles",
        En => "The video in your message couldn't be processed",
        Kl => "Oqariartuutinni video suliarineqarsinnaanngilaq",
    }
}

pub(super) fn media_failed_post(l: Locale) -> &'static str {
    match l {
        Da => "Videoen i dit opslag kunne ikke behandles",
        En => "The video in your post couldn't be processed",
        Kl => "Ilanngussanni video suliarineqarsinnaanngilaq",
    }
}

pub(super) fn dm_added(l: Locale, actor: &str) -> String {
    match l {
        Da => format!("{actor} tilføjede dig til en samtale"),
        En => format!("{actor} added you to a conversation"),
        Kl => format!("{} oqaloqatigiinnissamut ilannguppaatit", kl_of(actor)),
    }
}

pub(super) fn dm_group(l: Locale, actor: &str) -> String {
    match l {
        Da => format!("{actor} skrev i en gruppesamtale"),
        En => format!("{actor} wrote in a group conversation"),
        Kl => format!("{actor} eqimattat oqaloqatigiinnerannut allappoq"),
    }
}

pub(super) fn dm_direct(l: Locale, actor: &str) -> String {
    match l {
        Da => format!("{actor} sendte dig en besked"),
        En => format!("{actor} sent you a message"),
        Kl => format!("{} oqariartuummik nassippaatit", kl_of(actor)),
    }
}

pub(super) fn dm_reaction(l: Locale, actor: &str, emoji: &str) -> String {
    match l {
        Da | Kl => format!("{actor} reagerede med {emoji} på din besked"),
        En => format!("{actor} reacted {emoji} to your message"),
    }
}

pub(super) fn dm_left(l: Locale, actor: &str, group: bool) -> String {
    match l {
        Da | Kl => format!(
            "{actor} forlod jeres {}",
            if group { "gruppesamtale" } else { "samtale" }
        ),
        En => format!(
            "{actor} left your {}",
            if group { "group chat" } else { "conversation" }
        ),
    }
}

pub(super) fn dm_rejoined(l: Locale, actor: &str, group: bool) -> String {
    match l {
        Da | Kl => format!(
            "{actor} kom tilbage til jeres {}",
            if group { "gruppesamtale" } else { "samtale" }
        ),
        En => format!(
            "{actor} re-entered your {}",
            if group { "group chat" } else { "conversation" }
        ),
    }
}

/// A group call in notify mode: the push that opens the thread.
pub(super) fn call_started(l: Locale, actor: &str) -> String {
    match l {
        Da | Kl => format!("{actor} startede et opkald"),
        En => format!("{actor} started a call"),
    }
}

/// A missed 1:1 call, as a sentence that names the caller.
pub(super) fn call_missed_from(l: Locale, actor: &str, video: bool) -> String {
    match l {
        Da | Kl => format!(
            "Mistet {} fra {actor}",
            if video { "videoopkald" } else { "taleopkald" }
        ),
        En => format!(
            "Missed {} call from {actor}",
            if video { "video" } else { "voice" }
        ),
    }
}

pub(super) fn event_created(l: Locale, actor: &str, title: &str) -> String {
    match l {
        Da => format!("{actor} oprettede begivenheden «{title}»"),
        En => format!("{actor} created the event “{title}”"),
        Kl => format!("{actor} pisussamik pilersitsivoq: «{title}»"),
    }
}

/// `when` is [`series_when`]'s phrase ("hver tirsdag kl. 17.00").
pub(super) fn event_series_created(l: Locale, actor: &str, title: &str, when: &str) -> String {
    match l {
        Da | Kl => format!("{actor} oprettede serien «{title}», {when}"),
        En => format!("{actor} created the series “{title}”, {when}"),
    }
}

/// `nth` is the weekday's position in its month (2 = the second Tuesday).
/// Any `repeat` the original does not name reads as weekly.
pub(super) fn series_when(l: Locale, repeat: &str, weekday: &str, nth: u32, time: &str) -> String {
    match l {
        Da | Kl if repeat == "monthly" => format!("den {nth}. {weekday} i måneden kl. {time}"),
        Da | Kl => {
            let every = match repeat {
                "biweekly" => "2. ",
                "triweekly" => "3. ",
                _ => "",
            };
            format!("hver {every}{weekday} kl. {time}")
        }
        En if repeat == "monthly" => {
            // A month has at most five of a weekday.
            let ordinal = match nth {
                1 => "first",
                2 => "second",
                3 => "third",
                4 => "fourth",
                _ => "fifth",
            };
            format!("on the {ordinal} {weekday} of the month at {time}")
        }
        En => {
            let every = match repeat {
                "biweekly" => "second ",
                "triweekly" => "third ",
                _ => "",
            };
            format!("every {every}{weekday} at {time}")
        }
    }
}

pub(super) fn event_mention(l: Locale, actor: &str, title: &str) -> String {
    match l {
        Da => format!("{actor} nævnte dig i «{title}»"),
        En => format!("{actor} mentioned you in “{title}”"),
        Kl => format!("{} taavaatit {}", kl_of(actor), kl_title_in(title)),
    }
}

/// A new post in a groupless event's discussion.
pub(super) fn event_post(l: Locale, actor: &str, title: &str) -> String {
    match l {
        Da | Kl => format!("{actor} skrev et nyt opslag i «{title}»"),
        En => format!("{actor} wrote a new post in “{title}”"),
    }
}

pub(super) fn event_reminder(l: Locale, title: &str) -> String {
    match l {
        Da => format!("«{title}» starter om 1 time"),
        En => format!("“{title}” starts in an hour"),
        Kl => format!("«{title}» akunneq ataaseq qaangiuppat aallartissaaq"),
    }
}

pub(super) fn event_updated(l: Locale, title: &str) -> String {
    match l {
        Da => format!("«{title}» er blevet opdateret"),
        En => format!("“{title}” has been updated"),
        Kl => format!("«{title}» nutarterneqarpoq"),
    }
}

pub(super) fn event_cancelled(l: Locale, title: &str) -> String {
    match l {
        Da => format!("«{title}» er blevet aflyst"),
        En => format!("“{title}” has been cancelled"),
        Kl => format!("«{title}» taamaatinneqarpoq"),
    }
}

/// "Alle kommende" on a series: `from` is the day it stops ("5. december").
pub(super) fn event_cancelled_from(l: Locale, title: &str, from: &str) -> String {
    match l {
        Da | Kl => format!("«{title}» er aflyst fra {from}"),
        En => format!("“{title}” is cancelled from {from} on"),
    }
}

pub(super) fn event_rsvp(l: Locale, actors: &str, title: &str) -> String {
    match l {
        Da => format!("{actors} deltager i «{title}»"),
        En => format!("{actors} signed up for “{title}”"),
        Kl => format!(
            "{actors} {} {}",
            kl_verb(actors, "peqataassaaq", "peqataassapput"),
            kl_title_in(title)
        ),
    }
}

pub(super) fn event_full(l: Locale, title: &str) -> String {
    match l {
        Da => format!("«{title}» er nu fuldt booket"),
        En => format!("“{title}” is now fully booked"),
        Kl => format!("{} inissat tamakkerput", kl_title_in(title)),
    }
}

pub(super) fn event_editor_added(l: Locale, actor: &str, title: &str) -> String {
    match l {
        Da | Kl => format!("{actor} har gjort dig til redaktør af «{title}»"),
        En => format!("{actor} made you an editor of “{title}”"),
    }
}

pub(super) fn event_attendance_requested(l: Locale, actors: &str, title: &str) -> String {
    match l {
        Da | Kl => format!("{actors} anmoder om at deltage i «{title}»"),
        En => format!("{actors} requested to attend “{title}”"),
    }
}

pub(super) fn event_attendance_approved(l: Locale, title: &str) -> String {
    match l {
        Da | Kl => format!("Din anmodning om at deltage i «{title}» blev godkendt"),
        En => format!("Your request to attend “{title}” was approved"),
    }
}

pub(super) fn event_attendance_declined(l: Locale, title: &str) -> String {
    match l {
        Da | Kl => format!("Din anmodning om at deltage i «{title}» blev afvist"),
        En => format!("Your request to attend “{title}” was declined"),
    }
}

/// `message` is the organisers' own note, as they wrote it.
pub(super) fn event_attendance_declined_excerpt(l: Locale, message: &str) -> String {
    match l {
        Da | Kl => format!("Besked fra arrangørerne: {message}"),
        En => format!("Message from the organizers: {message}"),
    }
}

/// How many of one kind a post shared: whether it is exactly one, and the
/// number as JavaScript prints it.
pub(super) struct Count {
    pub is_one: bool,
    pub printed: String,
}

/// A post or comment with no text, only attachments: "Delte et billede og en
/// video". The kinds come in a fixed order: images, videos, audio, files;
/// `None` is a kind it has none of.
pub(super) fn shared_attachments(l: Locale, counts: &[Option<Count>; 4]) -> String {
    let (lead, and, one, many): (_, _, [&str; 4], [&str; 4]) = match l {
        Da | Kl => (
            "Delte",
            "og",
            ["et billede", "en video", "en lydfil", "en fil"],
            ["billeder", "videoer", "lydfiler", "filer"],
        ),
        En => (
            "Shared",
            "and",
            ["a photo", "a video", "an audio file", "a file"],
            ["photos", "videos", "audio files", "files"],
        ),
    };
    let parts: Vec<String> = counts
        .iter()
        .enumerate()
        .filter_map(|(kind, count)| {
            let count = count.as_ref()?;
            Some(if count.is_one {
                one[kind].to_owned()
            } else {
                format!("{} {}", count.printed, many[kind])
            })
        })
        .collect();
    let list = match parts.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} {and} {last}", rest.join(", ")),
        Some((only, _)) => only.clone(),
        None => String::new(),
    };
    format!("{lead} {list}")
}

/// What a code this build does not know says.
pub(super) fn fallback(l: Locale) -> &'static str {
    match l {
        Da => "Ny notifikation",
        En => "New notification",
        Kl => "Nalunaarut nutaaq",
    }
}
