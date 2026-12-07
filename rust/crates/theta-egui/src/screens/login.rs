use theta_client::types::AuthenticatedSession;
use theta_client::{Client, Pending};

use crate::i18n::{Key, Lang, t};
use crate::widgets::{busy_line, enter_pressed, error_line, error_text, labelled_text};

pub struct LoginScreen {
    base_url: String,
    email: String,
    password: String,
    pending: Option<Pending<AuthenticatedSession>>,
    error: Option<String>,
    focused_once: bool,
}

impl LoginScreen {
    pub fn new(base_url: &str) -> Self {
        Self {
            base_url: base_url.to_owned(),
            email: String::new(),
            password: String::new(),
            pending: None,
            error: None,
            focused_once: false,
        }
    }

    pub fn with_error(mut self, error: String) -> Self {
        self.error = Some(error);
        self
    }

    /// Returns the session once a login succeeds.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        client: &mut Client,
        lang: Lang,
    ) -> Option<AuthenticatedSession> {
        let mut logged_in = None;
        if let Some(result) = self.pending.as_mut().and_then(Pending::poll) {
            self.pending = None;
            // Not kept in memory longer than the request needs it.
            self.password.clear();
            match result {
                Ok(session) => logged_in = Some(session),
                Err(error) => self.error = Some(error_text(lang, &error)),
            }
        }

        let busy = self.pending.is_some();
        ui.heading(t(lang, Key::LoginHeading));
        ui.add_space(12.0);

        let mut submit = false;
        ui.add_enabled_ui(!busy, |ui| {
            labelled_text(
                ui,
                t(lang, Key::ServerUrl),
                egui::TextEdit::singleline(&mut self.base_url),
            );
            ui.add_space(6.0);
            let email = labelled_text(
                ui,
                t(lang, Key::Email),
                egui::TextEdit::singleline(&mut self.email),
            );
            if !self.focused_once {
                self.focused_once = true;
                email.request_focus();
            }
            submit |= enter_pressed(ui, &email);
            ui.add_space(6.0);
            let password = labelled_text(
                ui,
                t(lang, Key::Password),
                egui::TextEdit::singleline(&mut self.password).password(true),
            );
            submit |= enter_pressed(ui, &password);
            ui.add_space(12.0);
            submit |= ui.button(t(lang, Key::LogIn)).clicked();
        });

        if submit && !busy {
            if self.email.trim().is_empty() || self.password.is_empty() {
                self.error = Some(t(lang, Key::MissingCredentials).to_owned());
            } else {
                self.error = None;
                client.set_base_url(&self.base_url);
                client.set_session(None);
                self.pending = Some(client.login(self.email.trim(), &self.password));
            }
        }

        ui.add_space(8.0);
        if self.pending.is_some() {
            busy_line(ui, t(lang, Key::LoggingIn));
        }
        if let Some(error) = &self.error {
            error_line(ui, lang, error);
        }
        logged_in
    }
}
