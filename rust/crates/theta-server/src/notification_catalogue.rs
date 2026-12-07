//! Every **Notification** type and what it says. Ported from
//! `backend/src/modules/notifications/types.ts` (the registry) and
//! `backend/src/modules/notifications/render.ts` (the sentence, the link and
//! the template), with the wording of `backend/src/messages/notifications.ts`
//! in Danish, English and Greenlandic.
//!
//! Two things live here:
//!
//! - the registry: the 37 stored codes (1001 to 1037), the name each takes on
//!   the wire, the lists it is on (which the bell shows, which collapse and by
//!   what) and the preference switch that governs it;
//! - the renderer: from a stored row's type and payload to its sentence, its
//!   excerpt and its link, in the reader's language. The bell renders on every
//!   read and the push and mail jobs render again; all three call [`render`].
//!
//! A library: no route uses it yet. It is pure. The clock is an argument,
//! because two sentences print a year only when it is not the current one.
//!
//! # What is declined
//!
//! The original is JavaScript and a few of its answers follow from that
//! language, not from anything Theta decided. Where reproducing one would
//! mean porting a piece of V8, [`render`], [`excerpt`], [`href`] and
//! [`stored_group`] answer [`Declined`] instead, and the caller lets the
//! original answer. Nothing the original's producers write is declined:
//!
//! - a date in the payload that is not an RFC 3339 instant (`toISOString()`'s
//!   form, which is what the producers store) from 1996 on. `new Date()` reads
//!   a dozen other spellings, and Copenhagen's clock changed on other days
//!   before 1996;
//! - a number that is not a whole number JavaScript holds exactly, or a plain
//!   decimal (JavaScript prints the rest with an exponent or rounded), in a
//!   field the link or the sentence may print; a stored group id that is
//!   not a whole number; and a stored name `Bruger {id}` with an id past 2^53;
//! - an illegal-content category that is the name of a property every
//!   JavaScript object inherits (`toString`, `constructor`, ...): the original
//!   prints the function's source;
//! - an attachment count that is a string, a list or an object (`Number()`
//!   has a grammar of its own for those).
//!
//! # Proof
//!
//! `tests/notification_catalogue.rs` holds this module to files the original
//! computed (`rust/scripts/notifications/make-vectors.sh`): the registry, and
//! every type in every locale with one actor, two and many, with and without
//! each optional payload field.

mod messages;
mod render;
mod when;

pub use render::{
    Declined, Group, Notification, Params, Rendered, ReplyCounts, excerpt, href, render,
    stored_group,
};

/// A notification type: the code `notifications.notification_type` stores.
/// The codes are contract and are never renumbered.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum NotificationType {
    Reaction = 1001,
    MembershipApproved = 1002,
    MembershipRequest = 1003,
    GroupMention = 1004,
    Reply = 1005,
    InviteAccepted = 1006,
    EventCreated = 1007,
    EventReminder = 1008,
    EventUpdated = 1009,
    EventCancelled = 1010,
    EventRsvp = 1011,
    EventFull = 1012,
    ContentFlagged = 1013,
    PostRejected = 1014,
    CoComment = 1015,
    DirectMessage = 1016,
    DmReport = 1017,
    PostCreated = 1018,
    GroupComment = 1019,
    InviteReceived = 1020,
    MediaFailed = 1021,
    PendingApproval = 1022,
    EventMention = 1023,
    InviteeJoined = 1024,
    MembershipSuspended = 1025,
    MembershipSuspensionEnded = 1026,
    AppNotification = 1027,
    EventEditorAdded = 1028,
    EventAttendanceRequested = 1029,
    EventAttendanceApproved = 1030,
    EventAttendanceDeclined = 1031,
    JoinedViaSubGroup = 1032,
    GroupReportResolved = 1033,
    EventPost = 1034,
    ContentRemovedByTheta = 1035,
    GroupContentRemovedByTheta = 1036,
    ContentReportResolved = 1037,
}

/// The wire name of a code this build does not know (`UNKNOWN_WIRE_NAME`): a
/// row written by a newer deploy still has a `notificationType`.
pub const UNKNOWN_WIRE_NAME: &str = "unknown";

/// `wireNameFor`: the string a stored code becomes on the `/api/v1` wire.
pub fn wire_name_for(id: i64) -> &'static str {
    NotificationType::from_id(id).map_or(UNKNOWN_WIRE_NAME, NotificationType::wire_name)
}

/// The lists of `types.ts` a type can be on. Each names the original's export.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypeList {
    /// `ABOUT_ME_TYPES`: what the group bell's "når det angår mig" names.
    AboutMe,
    /// `BELL_TYPES`: what the bell lists. Everything but a direct message.
    Bell,
    /// `EVENT_TYPES`: links to an event, not a post.
    Event,
    /// `GROUPABLE_TYPES`: collapsed in the bell by (root post, type).
    Groupable,
    /// `GROUPABLE_BY_POST_TYPES`: within `Groupable`, the specific post must match too.
    GroupableByPost,
    /// `GROUPABLE_BY_EVENT_TYPES`: collapsed by (event, type).
    GroupableByEvent,
    /// `GROUPABLE_BY_TYPE_TYPES`: collapsed by type alone.
    GroupableByType,
    /// `GROUPABLE_BY_GROUP_TYPES`: collapsed by the row's group.
    GroupableByGroup,
    /// `GROUP_OVERRIDE_EXEMPT_TYPES`: no per-group setting silences it.
    GroupOverrideExempt,
    /// `INSTANT_OPT_IN_TYPES`: push and mail are opt-in, not opt-out.
    InstantOptIn,
    /// `NON_BELL_TYPES`: reachable only through its own surface.
    NonBell,
    /// `POST_AUTHOR_IDENTITY_TYPES`: names the author of the post it points
    /// at, so the identity is scrubbed when that post is anonymous.
    PostAuthorIdentity,
    /// `PUSH_GROUPED_TYPES`: pushed once, then held for the hour.
    PushGrouped,
    /// `RSVP_FOLLOWING_EVENT_TYPES`: news about an event the member answered.
    RsvpFollowingEvent,
}

/// Which preference switch governs a type: the `push_*` / `email_*` column
/// pairs on `notification_preferences`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PreferenceGroup {
    Activity,
    Reactions,
    Mentions,
    Groups,
    Events,
    Moderation,
    Messages,
    Posts,
    Invites,
}

impl PreferenceGroup {
    /// The original's name for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Activity => "activity",
            Self::Reactions => "reactions",
            Self::Mentions => "mentions",
            Self::Groups => "groups",
            Self::Events => "events",
            Self::Moderation => "moderation",
            Self::Messages => "messages",
            Self::Posts => "posts",
            Self::Invites => "invites",
        }
    }
}

/// Which per-group tri-state of `group_notification_overrides` answers for a type.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupOverrideField {
    Posts,
    Comments,
    Events,
}

impl GroupOverrideField {
    /// The original's name for it.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Posts => "postsOverride",
            Self::Comments => "commentsOverride",
            Self::Events => "eventsOverride",
        }
    }
}

impl NotificationType {
    /// Every type, in code order.
    pub const ALL: [Self; 37] = [
        Self::Reaction,
        Self::MembershipApproved,
        Self::MembershipRequest,
        Self::GroupMention,
        Self::Reply,
        Self::InviteAccepted,
        Self::EventCreated,
        Self::EventReminder,
        Self::EventUpdated,
        Self::EventCancelled,
        Self::EventRsvp,
        Self::EventFull,
        Self::ContentFlagged,
        Self::PostRejected,
        Self::CoComment,
        Self::DirectMessage,
        Self::DmReport,
        Self::PostCreated,
        Self::GroupComment,
        Self::InviteReceived,
        Self::MediaFailed,
        Self::PendingApproval,
        Self::EventMention,
        Self::InviteeJoined,
        Self::MembershipSuspended,
        Self::MembershipSuspensionEnded,
        Self::AppNotification,
        Self::EventEditorAdded,
        Self::EventAttendanceRequested,
        Self::EventAttendanceApproved,
        Self::EventAttendanceDeclined,
        Self::JoinedViaSubGroup,
        Self::GroupReportResolved,
        Self::EventPost,
        Self::ContentRemovedByTheta,
        Self::GroupContentRemovedByTheta,
        Self::ContentReportResolved,
    ];

    /// `notificationTypeName`: the type of a stored code, or `None` for a
    /// code this build does not know.
    pub fn from_id(id: i64) -> Option<Self> {
        Self::ALL.into_iter().find(|t| i64::from(t.id()) == id)
    }

    /// The stored code.
    pub fn id(self) -> i32 {
        self as i32
    }

    /// The original's key in `NOTIFICATION_TYPES`, then `WIRE_NAMES`' value.
    const fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::Reaction => ("reaction", "reaction"),
            Self::MembershipApproved => ("membershipApproved", "membership_approved"),
            Self::MembershipRequest => ("membershipRequest", "membership_request"),
            Self::GroupMention => ("groupMention", "group_mention"),
            Self::Reply => ("reply", "reply"),
            Self::InviteAccepted => ("inviteAccepted", "invite_accepted"),
            Self::EventCreated => ("eventCreated", "event_created"),
            Self::EventReminder => ("eventReminder", "event_reminder"),
            Self::EventUpdated => ("eventUpdated", "event_updated"),
            Self::EventCancelled => ("eventCancelled", "event_cancelled"),
            Self::EventRsvp => ("eventRsvp", "event_rsvp"),
            Self::EventFull => ("eventFull", "event_full"),
            Self::ContentFlagged => ("contentFlagged", "content_flagged"),
            Self::PostRejected => ("postRejected", "post_rejected"),
            Self::CoComment => ("coComment", "co_comment"),
            Self::DirectMessage => ("directMessage", "direct_message"),
            Self::DmReport => ("dmReport", "dm_report"),
            Self::PostCreated => ("postCreated", "post_created"),
            Self::GroupComment => ("groupComment", "group_comment"),
            Self::InviteReceived => ("inviteReceived", "invite_received"),
            Self::MediaFailed => ("mediaFailed", "media_failed"),
            Self::PendingApproval => ("pendingApproval", "pending_approval"),
            Self::EventMention => ("eventMention", "event_mention"),
            Self::InviteeJoined => ("inviteeJoined", "invitee_joined"),
            Self::MembershipSuspended => ("membershipSuspended", "membership_suspended"),
            Self::MembershipSuspensionEnded => {
                ("membershipSuspensionEnded", "membership_suspension_ended")
            }
            Self::AppNotification => ("appNotification", "app_notification"),
            Self::EventEditorAdded => ("eventEditorAdded", "event_editor_added"),
            Self::EventAttendanceRequested => {
                ("eventAttendanceRequested", "event_attendance_requested")
            }
            Self::EventAttendanceApproved => {
                ("eventAttendanceApproved", "event_attendance_approved")
            }
            Self::EventAttendanceDeclined => {
                ("eventAttendanceDeclined", "event_attendance_declined")
            }
            Self::JoinedViaSubGroup => ("joinedViaSubGroup", "joined_via_sub_group"),
            Self::GroupReportResolved => ("groupReportResolved", "group_report_resolved"),
            Self::EventPost => ("eventPost", "event_post"),
            Self::ContentRemovedByTheta => ("contentRemovedByTheta", "content_removed_by_theta"),
            Self::GroupContentRemovedByTheta => (
                "groupContentRemovedByTheta",
                "group_content_removed_by_theta",
            ),
            Self::ContentReportResolved => ("contentReportResolved", "content_report_resolved"),
        }
    }

    /// The original's name for the type (`NotificationTypeName`).
    pub fn name(self) -> &'static str {
        self.names().0
    }

    /// `WIRE_NAMES`: `notificationType` on the `/api/v1` wire.
    pub fn wire_name(self) -> &'static str {
        self.names().1
    }

    /// `LEGACY_NAMES`: what the Ruby side called it. Only the first seventeen
    /// types have one.
    pub fn legacy_name(self) -> Option<&'static str> {
        Some(match self {
            Self::Reaction => "theta_reaction",
            Self::MembershipApproved => "theta_membership_approved",
            Self::MembershipRequest => "theta_membership_request",
            Self::GroupMention => "theta_group_mention",
            Self::Reply => "theta_reply",
            Self::InviteAccepted => "theta_invite_accepted",
            Self::EventCreated => "theta_event_created",
            Self::EventReminder => "theta_event_reminder",
            Self::EventUpdated => "theta_event_updated",
            Self::EventCancelled => "theta_event_cancelled",
            Self::EventRsvp => "theta_event_rsvp",
            Self::EventFull => "theta_event_full",
            Self::ContentFlagged => "theta_content_flagged",
            Self::PostRejected => "theta_post_rejected",
            Self::CoComment => "theta_co_comment",
            Self::DirectMessage => "theta_direct_message",
            Self::DmReport => "theta_dm_report",
            _ => return None,
        })
    }

    /// Whether the type is on one of the original's lists.
    pub fn is_in(self, list: TypeList) -> bool {
        match list {
            TypeList::AboutMe => matches!(
                self,
                Self::Reply
                    | Self::CoComment
                    | Self::Reaction
                    | Self::GroupMention
                    | Self::EventMention
            ),
            TypeList::Bell => self != Self::DirectMessage,
            TypeList::NonBell => self == Self::DirectMessage,
            TypeList::Event => matches!(
                self,
                Self::EventCreated
                    | Self::EventReminder
                    | Self::EventUpdated
                    | Self::EventCancelled
                    | Self::EventRsvp
                    | Self::EventFull
                    | Self::EventMention
                    | Self::EventEditorAdded
                    | Self::EventAttendanceRequested
                    | Self::EventAttendanceApproved
                    | Self::EventAttendanceDeclined
            ),
            TypeList::Groupable => matches!(
                self,
                Self::Reaction
                    | Self::GroupMention
                    | Self::Reply
                    | Self::CoComment
                    | Self::GroupComment
            ),
            TypeList::GroupableByPost => self == Self::Reaction,
            TypeList::GroupableByEvent => {
                matches!(self, Self::EventRsvp | Self::EventAttendanceRequested)
            }
            TypeList::GroupableByType => self == Self::InviteeJoined,
            TypeList::GroupableByGroup => self == Self::JoinedViaSubGroup,
            TypeList::GroupOverrideExempt => matches!(
                self,
                Self::GroupReportResolved
                    | Self::ContentRemovedByTheta
                    | Self::ContentReportResolved
            ),
            TypeList::InstantOptIn => self == Self::EventCreated,
            TypeList::PostAuthorIdentity => matches!(
                self,
                Self::Reply
                    | Self::CoComment
                    | Self::GroupMention
                    | Self::ContentFlagged
                    | Self::PendingApproval
                    | Self::PostCreated
                    | Self::GroupComment
            ),
            TypeList::PushGrouped => matches!(
                self,
                Self::InviteeJoined | Self::EventRsvp | Self::EventAttendanceRequested
            ),
            TypeList::RsvpFollowingEvent => matches!(
                self,
                Self::EventReminder
                    | Self::EventUpdated
                    | Self::EventCancelled
                    | Self::EventRsvp
                    | Self::EventFull
            ),
        }
    }

    /// Whether a row of this type can stand for several actors in the bell:
    /// it is on one of the four lists that collapse rows.
    pub fn collapses(self) -> bool {
        self.is_in(TypeList::Groupable)
            || self.is_in(TypeList::GroupableByEvent)
            || self.is_in(TypeList::GroupableByType)
            || self.is_in(TypeList::GroupableByGroup)
    }

    /// `PREFERENCE_GROUP`. Every type has one today; the original delivers a
    /// type without one always, so the answer stays optional.
    pub fn preference_group(self) -> Option<PreferenceGroup> {
        Some(match self {
            Self::Reaction => PreferenceGroup::Reactions,
            Self::Reply | Self::CoComment | Self::MediaFailed | Self::AppNotification => {
                PreferenceGroup::Activity
            }
            Self::GroupMention | Self::EventMention => PreferenceGroup::Mentions,
            Self::MembershipApproved
            | Self::MembershipRequest
            | Self::InviteAccepted
            | Self::JoinedViaSubGroup
            | Self::InviteReceived => PreferenceGroup::Groups,
            Self::EventCreated
            | Self::EventReminder
            | Self::EventUpdated
            | Self::EventCancelled
            | Self::EventRsvp
            | Self::EventFull
            | Self::EventEditorAdded
            | Self::EventAttendanceRequested
            | Self::EventAttendanceApproved
            | Self::EventAttendanceDeclined
            | Self::EventPost => PreferenceGroup::Events,
            Self::ContentFlagged
            | Self::PendingApproval
            | Self::PostRejected
            | Self::DmReport
            | Self::MembershipSuspended
            | Self::MembershipSuspensionEnded
            | Self::GroupReportResolved
            | Self::ContentRemovedByTheta
            | Self::GroupContentRemovedByTheta
            | Self::ContentReportResolved => PreferenceGroup::Moderation,
            Self::DirectMessage => PreferenceGroup::Messages,
            Self::PostCreated | Self::GroupComment => PreferenceGroup::Posts,
            Self::InviteeJoined => PreferenceGroup::Invites,
        })
    }

    /// `MODERATION_TYPE_IDS`: a report, a hold, a decision. Opening the post
    /// such a notice names does not read it.
    pub fn is_moderation(self) -> bool {
        self.preference_group() == Some(PreferenceGroup::Moderation)
    }

    /// `groupOverrideFieldFor`.
    pub fn group_override_field(self) -> Option<GroupOverrideField> {
        match self {
            Self::PostCreated => Some(GroupOverrideField::Posts),
            Self::GroupComment => Some(GroupOverrideField::Comments),
            Self::EventCreated => Some(GroupOverrideField::Events),
            _ => None,
        }
    }

    /// `muteCategoryFor`: the kind "vis mig mindre som dette" may switch off.
    /// Never a moderation notice, and never a request waiting on the reader.
    pub fn mute_category(self) -> Option<PreferenceGroup> {
        let withheld = matches!(
            self,
            Self::MembershipRequest | Self::EventAttendanceRequested
        );
        self.preference_group()
            .filter(|group| *group != PreferenceGroup::Moderation && !withheld)
    }
}
