//! `/grupper/{slug}/dokumenter`: a group's document folders, the shelf at the
//! top of next-app's documents tab (`app/grupper/[slug]/dokumenter/page.tsx`,
//! `FolderCard`). Read on the server, as the browser, and handed to the
//! browser with the page.
//!
//! A viewer the content rule refuses gets the server's own 404 sentence under
//! the group's name, which the page rule shows them.
//!
//! NOT HERE YET (#128): the group header and its tabs, opening a folder, the
//! file list and its search and paging, uploading, moving, renaming and
//! deleting, the lock panel for a group whose content the viewer may not read.

use dioxus::prelude::*;
use theta_client::ApiError;
use theta_client::types::{DocumentFolder, GroupHeading};

use crate::locale::{Locale, use_locale};
use crate::text::{documents_title, file_count, t};

/// What the server said, in a form that travels with the page.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
enum Shelf {
    Folders(GroupHeading, Vec<DocumentFolder>),
    /// The group is there (its page rule) and its content is not: the
    /// server's sentence for the folders' 404.
    Refused(GroupHeading, String),
    /// No such group for this viewer, or nothing could be read: the server's
    /// sentence.
    Missing(String),
}

async fn read(slug: String, locale: Locale) -> Shelf {
    let client = crate::api::client();
    // The server's own sentence when it answered; next-app's "try again"
    // when nothing came back that could be shown.
    let message = |err: ApiError| match err {
        ApiError::Api { message, .. } => message,
        _ => t(locale, "auth.somethingWentWrong").to_owned(),
    };
    let group = match client.group_heading(&slug).await {
        Ok(group) => group,
        Err(err) => return Shelf::Missing(message(err)),
    };
    match client.document_folders(&slug).await {
        Ok(folders) => Shelf::Folders(group, folders),
        Err(err) => Shelf::Refused(group, message(err)),
    }
}

#[component]
pub fn Documents(slug: String) -> Element {
    let locale = use_locale()?;
    let shelf = use_server_future(move || read(slug.clone(), locale))?;
    let shelf = shelf.read();
    let Some(shelf) = shelf.as_ref() else {
        return rsx! {};
    };
    let (group, body) = match shelf {
        Shelf::Missing(sentence) => {
            return rsx! {
                document::Title { "Theta" }
                main { class: "group-page not-found",
                    p { {sentence.clone()} }
                }
            };
        }
        Shelf::Refused(group, sentence) => {
            (group, rsx! { p { class: "not-found", {sentence.clone()} } })
        }
        Shelf::Folders(group, folders) => (
            group,
            rsx! {
                if !folders.is_empty() {
                    ul { class: "shelf",
                        for folder in folders.iter() {
                            li { key: "{folder.id}", class: "folder",
                                span { class: "folder-icon", FolderIcon {} }
                                span { class: "folder-text",
                                    span { class: "folder-name", {folder.name.clone()} }
                                    span { class: "folder-count", {file_count(locale, folder.document_count)} }
                                }
                            }
                        }
                    }
                }
            },
        ),
    };
    rsx! {
        document::Title { "{crate::title(&documents_title(locale, &group.name))}" }
        main { class: "group-page",
            h1 { class: "group-name", {group.name.clone()} }
            h2 { class: "sr-only", {t(locale, "groupHeader.tabDocuments")} }
            {body}
        }
    }
}

/// `FolderIcon` (lucide's folder), drawn for the eye only.
#[component]
fn FolderIcon() -> Element {
    rsx! {
        svg {
            width: "20",
            height: "20",
            view_box: "0 0 24 24",
            fill: "none",
            stroke: "currentColor",
            stroke_width: "2",
            stroke_linecap: "round",
            stroke_linejoin: "round",
            "aria-hidden": "true",
            path { d: "M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z" }
        }
    }
}
