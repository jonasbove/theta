use theta_client::types::{DocumentFolder, Me};
use theta_client::{ApiError, Client, Pending};

use crate::i18n::{Key, Lang, t};
use crate::widgets::{busy_line, enter_pressed, error_line, error_text, labelled_text};

pub enum HomeEvent {
    LoggedOut,
    /// `/me` answered "signed out" although we believed we had a session.
    SessionLost,
}

pub struct HomeScreen {
    user: Me,
    /// Re-reads `/me` once on entry: it proves the session carrier (bearer
    /// token or cookie) actually works, which the login response alone does not.
    confirm: Option<Pending<Option<Me>>>,
    logout: Option<Pending<()>>,
    logout_error: Option<String>,
    group_ref: String,
    folders_pending: Option<Pending<Vec<DocumentFolder>>>,
    folders: Option<Result<Vec<DocumentFolder>, ApiError>>,
}

impl HomeScreen {
    pub fn new(user: Me, client: &Client) -> Self {
        Self {
            user,
            confirm: Some(client.me()),
            logout: None,
            logout_error: None,
            group_ref: String::new(),
            folders_pending: None,
            folders: None,
        }
    }

    pub fn ui(&mut self, ui: &mut egui::Ui, client: &Client, lang: Lang) -> Option<HomeEvent> {
        if let Some(event) = self.poll(lang) {
            return Some(event);
        }

        ui.heading(self.user.display_name());
        ui.label(format!("{} {}", t(lang, Key::SignedInAs), self.user.email));
        ui.add_space(6.0);

        if self.logout.is_some() {
            busy_line(ui, t(lang, Key::LoggingOut));
        } else if ui.button(t(lang, Key::LogOut)).clicked() {
            self.logout_error = None;
            self.logout = Some(client.logout());
        }
        if let Some(error) = &self.logout_error {
            error_line(ui, lang, error);
        }

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(12.0);
        self.folders_ui(ui, client, lang);
        None
    }

    fn poll(&mut self, lang: Lang) -> Option<HomeEvent> {
        if let Some(result) = self.confirm.as_mut().and_then(Pending::poll) {
            self.confirm = None;
            match result {
                Ok(Some(user)) => self.user = user,
                Ok(None) => return Some(HomeEvent::SessionLost),
                // A transport hiccup is not proof the session is gone.
                Err(error) => log::warn!("GET /me failed: {error}"),
            }
        }
        if let Some(result) = self.logout.as_mut().and_then(Pending::poll) {
            self.logout = None;
            match result {
                Ok(()) => return Some(HomeEvent::LoggedOut),
                Err(error) => self.logout_error = Some(error_text(lang, &error)),
            }
        }
        if let Some(result) = self.folders_pending.as_mut().and_then(Pending::poll) {
            self.folders_pending = None;
            self.folders = Some(result);
        }
        None
    }

    fn folders_ui(&mut self, ui: &mut egui::Ui, client: &Client, lang: Lang) {
        ui.strong(t(lang, Key::FoldersHeading));
        ui.add_space(6.0);

        let busy = self.folders_pending.is_some();
        let mut submit = false;
        ui.add_enabled_ui(!busy, |ui| {
            let input = labelled_text(
                ui,
                t(lang, Key::GroupRef),
                egui::TextEdit::singleline(&mut self.group_ref)
                    .hint_text(t(lang, Key::GroupRefHint)),
            );
            submit |= enter_pressed(ui, &input);
            ui.add_space(6.0);
            let has_ref = !self.group_ref.trim().is_empty();
            submit |= ui
                .add_enabled(has_ref, egui::Button::new(t(lang, Key::ShowFolders)))
                .clicked();
        });
        if submit && !busy && !self.group_ref.trim().is_empty() {
            self.folders = None;
            self.folders_pending = Some(client.document_folders(&self.group_ref));
        }

        ui.add_space(8.0);
        if self.folders_pending.is_some() {
            busy_line(ui, t(lang, Key::Loading));
        }
        match &self.folders {
            None => {}
            Some(Err(error)) => error_line(ui, lang, &error_text(lang, error)),
            Some(Ok(folders)) if folders.is_empty() => {
                ui.label(t(lang, Key::NoFolders));
            }
            Some(Ok(folders)) => {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for folder in folders {
                        ui.label(format!(
                            "{} ({} {})",
                            folder.name,
                            folder.document_count,
                            t(lang, Key::DocumentCount)
                        ));
                    }
                });
            }
        }
    }
}
