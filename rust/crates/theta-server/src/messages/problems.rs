//! The default sentence of every problem code. Ported from
//! `backend/src/messages/problems.ts`; `crate::problem` is the only reader.

use crate::locale::Locale;
use crate::problem::Problem as P;

/// `[da, en, kl]`.
pub(crate) fn sides(problem: P) -> [&'static str; 3] {
    match problem {
        P::BadRequest => [
            "Ugyldig forespørgsel.",
            "Invalid request.",
            "Apeqquteqaat atorsinnaanngitsoq.",
        ],
        P::UnknownParameter => [
            "Ukendt parameter.",
            "Unknown parameter.",
            "Uuttuut ilisimaneqanngitsoq.",
        ],
        P::CursorMismatch => [
            "Siden kan ikke hentes igen. Prøv at genindlæse.",
            "This page can't be loaded again. Try reloading.",
            "Qupperneq aaneqaqqissinnaanngilaq. Nutaamik misileeqqikkina.",
        ],
        P::ScopeRequired => [
            "Forespørgslen mangler en afgrænsning.",
            "The request needs to be narrowed down.",
            "Apeqquteqaammut killingiussisimaneq amigaataavoq.",
        ],
        P::ReadOnlyField => [
            "Feltet kan ikke ændres.",
            "This field can't be changed.",
            "Immersugassaq allanngortinneqarsinnaanngilaq.",
        ],
        P::Unauthenticated => [
            "Du skal være logget ind.",
            "You need to sign in.",
            "Isersimasussaavutit.",
        ],
        P::Forbidden => [
            "Du har ikke adgang til dette.",
            "You don't have access to this.",
            "Uunga isersinnaatitaanngilatit.",
        ],
        P::MembershipRequired => [
            "Du skal være medlem af gruppen.",
            "You need to be a member of the group.",
            "Eqimattamut ilaasortaassariaqarputit.",
        ],
        P::ParentMembershipRequired => [
            "Gruppen er kun for medlemmer af overgruppen.",
            "The group is only for members of its parent group.",
            "Gruppen er kun for medlemmer af overgruppen.",
        ],
        P::ApprovalRequired => [
            "Begivenheden kræver arrangørernes godkendelse.",
            "This event needs the organisers' approval.",
            "Begivenheden kræver arrangørernes godkendelse.",
        ],
        P::VerificationRequired => [
            "Gruppen kræver et bekræftet medlemskab.",
            "The group requires a verified membership.",
            "Gruppen kræver et bekræftet medlemskab.",
        ],
        P::IdentityVerificationRequired => [
            "Du skal verificere din identitet, før du kan gøre dette. Åbn Indstillinger og vælg Verificering.",
            "You need to verify your identity before you can do this. Open Settings and choose Verification.",
            "Du skal verificere din identitet, før du kan gøre dette. Åbn Indstillinger og vælg Verificering.",
        ],
        P::JoinHeld => [
            "Dit ønske om at blive medlem er gemt og går videre, så snart du er verificeret. Åbn Indstillinger og vælg Verificering.",
            "Your wish to join is saved and goes ahead as soon as you're verified. Open Settings and choose Verification.",
            "Dit ønske om at blive medlem er gemt og går videre, så snart du er verificeret. Åbn Indstillinger og vælg Verificering.",
        ],
        P::GroupCreationHeld => [
            "Fællesskabet bliver oprettet, så snart du har verificeret din identitet. Åbn Indstillinger og vælg Verificering.",
            "The community will be created as soon as you have verified your identity. Open Settings and choose Verification.",
            "Fællesskabet bliver oprettet, så snart du har verificeret din identitet. Åbn Indstillinger og vælg Verificering.",
        ],
        P::UserNotEligible => [
            "Personen har ikke givet appen adgang eller er ikke aktivt medlem af gruppen.",
            "The person has not given the app access or is not an active member of the group.",
            "Personen har ikke givet appen adgang eller er ikke aktivt medlem af gruppen.",
        ],
        P::InvalidCredentials => [
            "Forkert brugernavn eller adgangskode.",
            "Wrong username or password.",
            "Atuisup atia imaluunniit isissutissaq kukkusoq.",
        ],
        P::ClientHeaderRequired => [
            "Ugyldig klient.",
            "Invalid client.",
            "Sullitaq atorsinnaanngitsoq.",
        ],
        P::NotFound => ["Blev ikke fundet.", "Not found.", "Nassaarineqanngilaq."],
        P::Conflict => [
            "Handlingen er i konflikt med den nuværende tilstand.",
            "This conflicts with the current state.",
            "Iliuuseq maanna pisunut akerliuvoq.",
        ],
        P::AlreadyMember => [
            "Du er allerede medlem.",
            "You're already a member.",
            "Ilaasortaareerputit.",
        ],
        P::LastAdmin => [
            "Gruppen skal have mindst én administrator.",
            "The group must have at least one admin.",
            "Eqimattami ikinnerpaamik ataatsimik aqutsisoqassaaq.",
        ],
        P::AudienceChangeRemovesMembers => [
            "Nogle medlemmer er ikke med i overgruppen. Se hvem, før du ændrer det.",
            "Some members are not in the parent group. See who before you change it.",
            "Nogle medlemmer er ikke med i overgruppen. Se hvem, før du ændrer det.",
        ],
        P::ShortcodeTaken => [
            "Koden er allerede i brug.",
            "That code is already in use.",
            "Kodi atorneqareerpoq.",
        ],
        P::EventAtCapacity => [
            "Begivenheden er fuldt booket.",
            "The event is fully booked.",
            "Pisussami inissat tamarmik atorneqareerput.",
        ],
        P::CallInProgress => [
            "Der er allerede et opkald i gang i samtalen.",
            "There is already a call in this conversation.",
            "Der er allerede et opkald i gang i samtalen.",
        ],
        P::AlreadyInCall => [
            "Du er allerede i et opkald.",
            "You're already in a call.",
            "Du er allerede i et opkald.",
        ],
        P::CallAlreadyAnswered => [
            "Opkaldet er allerede besvaret.",
            "The call has already been answered.",
            "Opkaldet er allerede besvaret.",
        ],
        P::CallFull => [
            "Der er ikke plads til flere i opkaldet.",
            "There's no room for more people in the call.",
            "Der er ikke plads til flere i opkaldet.",
        ],
        P::IdempotencyKeyReused => [
            "Nøglen er allerede brugt til en anden anmodning.",
            "This key has already been used for a different request.",
            "Matuersaat apeqquteqaammut allamut atorneqareerpoq.",
        ],
        P::LinearIssueInFlight => [
            "Der oprettes allerede en Linear-sag for denne feedback. Prøv igen om lidt.",
            "A Linear issue is already being created for this feedback. Try again in a moment.",
            "Suliassamut Linearimut isummersorfissaq pilersinneqareerpoq. Erniinnaq misileeqqikkina.",
        ],
        P::CprAlreadyBound => [
            "CPR-nummeret er allerede knyttet til en anden konto.",
            "This CPR number is already linked to another account.",
            "Inuup normua kontomut allamut atareerpoq.",
        ],
        P::AppRefused => [
            "Appen afviste handlingen.",
            "The app refused the action.",
            "Appen afviste handlingen.",
        ],
        P::Gone => [
            "Linket er udløbet.",
            "The link has expired.",
            "Linki atorunnaareerpoq.",
        ],
        P::CallEnded => [
            "Opkaldet er slut.",
            "The call has ended.",
            "Opkaldet er slut.",
        ],
        P::VersionMismatch => [
            "Indholdet er ændret af en anden. Genindlæs og prøv igen.",
            "Someone else has changed this. Reload and try again.",
            "Imarisaq allamit allanngortinneqarpoq. Nutarteqqillugu misileeqqigit.",
        ],
        P::PayloadTooLarge => [
            "Filen er for stor.",
            "The file is too large.",
            "Fili angivallaarpoq.",
        ],
        P::UnsupportedMediaType => [
            "Filtypen understøttes ikke.",
            "This file type isn't supported.",
            "Filip suussusaa ikorfartorneqanngilaq.",
        ],
        P::ValidationFailed => [
            "Ugyldige felter.",
            "Invalid fields.",
            "Immersugassat atorsinnaanngitsut.",
        ],
        P::GroupTooDeep => [
            "Grupper kan højst ligge i 3 niveauer.",
            "Groups can be at most 3 levels deep.",
            "Grupper kan højst ligge i 3 niveauer.",
        ],
        P::GroupCycle => [
            "En gruppe kan ikke flyttes ind under sin egen undergruppe.",
            "A group cannot be moved under its own subgroup.",
            "En gruppe kan ikke flyttes ind under sin egen undergruppe.",
        ],
        P::BodyEmpty => [
            "Indholdet er tomt.",
            "The content is empty.",
            "Imaqanngilaq.",
        ],
        P::AttachmentNotOwned => [
            "Filen tilhører en anden bruger.",
            "The file belongs to another user.",
            "Fili atuisup allap pigaa.",
        ],
        P::AnonymousNotAllowed => [
            "Gruppen tillader ikke anonyme opslag.",
            "The group doesn't allow anonymous posts.",
            "Eqimattap allagarsiussat ateqanngitsut akuerineq ajorpai.",
        ],
        P::PinOutsideDenmark => [
            "Nålen skal sidde i Danmark.",
            "The pin must be in Denmark.",
            "Nålen skal sidde i Danmark.",
        ],
        P::NotOwned => [
            "Filen tilhører en anden bruger.",
            "The file belongs to another user.",
            "Fili atuisup allap pigaa.",
        ],
        P::IntegrationNotConfigured => [
            "Integrationen er ikke sat op i dette miljø.",
            "The integration isn't set up in this environment.",
            "Avatangiisini uani ilanngunnissaq aaqqissuunneqarsimanngilaq.",
        ],
        P::NothingToTranscribe => [
            "Der er ingen stemmebesked at transskribere.",
            "There's no voice message to transcribe.",
            "Nipikkut oqariartuummik allagaanngortitassaqanngilaq.",
        ],
        P::NoRecipientAddress => [
            "Brugeren har ingen e-mailadresse.",
            "The user has no email address.",
            "Atuisoq e-maileqanngilaq.",
        ],
        P::EmailDisabled => [
            "E-mails er slået fra i indstillingerne.",
            "Emails are switched off in the settings.",
            "E-mailit nalunaarsuiffinni qameqqavoq.",
        ],
        P::LinearUnavailable => [
            "Linear kunne ikke nås. Prøv igen om lidt.",
            "Linear couldn't be reached. Try again in a moment.",
            "Linear attaveqarfigineqarsinnaanngilaq. Erniinnaq misileeqqikkina.",
        ],
        P::MediaUnreadable => [
            "Filen kunne ikke hentes fra fillageret.",
            "The file couldn't be fetched from file storage.",
            "Filinut toqqorsivimmit fili aaneqarsinnaanngilaq.",
        ],
        P::AudioTranscodeFailed => [
            "Lyden kunne ikke konverteres til det format, transskriberingen kræver.",
            "The audio couldn't be converted to the format transcription needs.",
            "Nipi allagaanngortitsinerup piumasaatut ilusilerlugu nuunneqarsinnaanngilaq.",
        ],
        P::TranscriptionUnavailable => [
            "Transskriberingstjenesten svarede ikke.",
            "The transcription service didn't respond.",
            "Allagaanngortitsinermut kiffartuussivik akinngilaq.",
        ],
        P::VideoHostUnavailable => [
            "Videoen kunne ikke uploades lige nu. Prøv igen om lidt.",
            "The video couldn't be uploaded right now. Try again in a moment.",
            "Video maannakkut ilineqarsinnaanngilaq. Erniinnaq misileeqqikkina.",
        ],
        P::AppUnavailable => [
            "Appen svarede ikke. Prøv igen.",
            "The app did not answer. Try again.",
            "Appen svarede ikke. Prøv igen.",
        ],
        P::DmUnavailable => [
            "Beskeder er midlertidigt utilgængelige",
            "Messages are temporarily unavailable",
            "Oqariartuutit maannakkut takuneqarsinnaanngillat",
        ],
        P::SearchTimedOut => [
            "Søgningen tog så lang tid, at vi stoppede den. Vi stopper en søgning efter 30 sekunder, så én langsom søgning ikke gør Theta langsom for alle andre.",
            "The search took so long that we stopped it. We stop a search after 30 seconds, so one slow search doesn't slow Theta down for everyone else.",
            "Søgningen tog så lang tid, at vi stoppede den. Vi stopper en søgning efter 30 sekunder, så én langsom søgning ikke gør Theta langsom for alle andre.",
        ],
        P::PlacesUnavailable => [
            "Adressesøgningen virker ikke lige nu.",
            "Address search is not available right now.",
            "Adressesøgningen virker ikke lige nu.",
        ],
        P::RateLimited => [
            "For mange forespørgsler. Prøv igen om lidt.",
            "Too many requests. Try again in a moment.",
            "Apeqqutigaatit amerlavallaarput. Erniinnaq misileeqqikkina.",
        ],
        P::InternalError => [
            "Der opstod en serverfejl.",
            "A server error occurred.",
            "Serverimi kukkusoqarpoq.",
        ],
        P::NotImplemented => [
            "Dette endpoint er ikke implementeret endnu.",
            "This endpoint hasn't been implemented yet.",
            "Naanera una suli pilersinneqanngilaq.",
        ],
    }
}

/// `unknownParameterNamed`: `unknownParameter`, naming the offending keys.
pub(crate) fn unknown_parameter_named(keys: &str, locale: Locale) -> String {
    match locale {
        Locale::Da => format!("Ukendt parameter: {keys}."),
        Locale::En => format!("Unknown parameter: {keys}."),
        Locale::Kl => format!("Uuttuut ilisimaneqanngitsoq: {keys}."),
    }
}

/// `invalidValue`: a validation entry that arrived with no message of its own.
pub(crate) const INVALID_VALUE: [&str; 3] = [
    "Ugyldig værdi.",
    "Invalid value.",
    "Nalinga atorsinnaanngitsoq.",
];
