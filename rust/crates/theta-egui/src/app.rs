use theta_client::types::Me;
use theta_client::{Client, Pending, Session};

use crate::i18n::{Key, Lang, t};
use crate::screens::home::{HomeEvent, HomeScreen};
use crate::screens::login::LoginScreen;
use crate::widgets::busy_line;

enum Screen {
    /// Web only: a reload keeps the HttpOnly cookie, so ask `/me` before
    /// showing a login form to somebody who is already signed in.
    Probing(Pending<Option<Me>>),
    Login(LoginScreen),
    Home(Box<HomeScreen>),
}

pub struct ThetaApp {
    client: Client,
    lang: Lang,
    screen: Screen,
}

impl ThetaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        // The default focus outline is one pixel; make it hard to miss.
        cc.egui_ctx
            .global_style_mut(|style| style.visuals.selection.stroke.width = 2.0);

        let ctx = cc.egui_ctx.clone();
        let mut client =
            Client::new(&default_base_url(cc)).with_wake(move || ctx.request_repaint());
        let lang = Lang::default();
        client.set_locale(Some(lang.locale()));

        let screen = if cfg!(target_arch = "wasm32") {
            client.set_session(Some(Session::Cookie));
            Screen::Probing(client.me())
        } else {
            Screen::Login(LoginScreen::new(client.base_url()))
        };
        Self {
            client,
            lang,
            screen,
        }
    }

    fn show_login(&mut self, error: Option<Key>) {
        self.client.set_session(None);
        let mut login = LoginScreen::new(self.client.base_url());
        if let Some(key) = error {
            login = login.with_error(t(self.lang, key).to_owned());
        }
        self.screen = Screen::Login(login);
    }

    fn language_picker(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            ui.label(t(self.lang, Key::Language));
            for lang in Lang::ALL {
                if ui.radio_value(&mut self.lang, lang, lang.name()).changed() {
                    self.client.set_locale(Some(lang.locale()));
                }
            }
        });
    }
}

/// Native talks to the local dev server; a web build talks to the origin that served it.
fn default_base_url(cc: &eframe::CreationContext<'_>) -> String {
    #[cfg(target_arch = "wasm32")]
    {
        cc.integration_info.web_info.location.origin.clone()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = cc;
        "http://localhost:4000".to_owned()
    }
}

impl eframe::App for ThetaApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let before = std::mem::discriminant(&self.screen);
        self.screen_ui(ui);
        // The pass that switches screens drew the old one (or nothing), and no
        // request is in flight to wake the next pass.
        if std::mem::discriminant(&self.screen) != before {
            ui.ctx().request_repaint();
        }
    }
}

impl ThetaApp {
    fn screen_ui(&mut self, ui: &mut egui::Ui) {
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(480.0);
                self.language_picker(ui);
                ui.separator();
                ui.add_space(12.0);

                let lang = self.lang;
                match &mut self.screen {
                    Screen::Probing(pending) => match pending.poll() {
                        None => busy_line(ui, t(lang, Key::CheckingSession)),
                        Some(Ok(Some(user))) => {
                            self.screen =
                                Screen::Home(Box::new(HomeScreen::new(user, &self.client)));
                        }
                        // Signed out, or the server is unreachable: the login
                        // form is where either gets resolved.
                        Some(Ok(None) | Err(_)) => self.show_login(None),
                    },
                    Screen::Login(login) => {
                        if let Some(session) = login.ui(ui, &mut self.client, lang) {
                            self.client.set_session(Some(Session::from_login(&session)));
                            let home = HomeScreen::new(session.user, &self.client);
                            self.screen = Screen::Home(Box::new(home));
                        }
                    }
                    Screen::Home(home) => match home.ui(ui, &self.client, lang) {
                        None => {}
                        Some(HomeEvent::LoggedOut) => self.show_login(None),
                        Some(HomeEvent::SessionLost) => {
                            self.show_login(Some(Key::SessionNotEstablished));
                        }
                    },
                }
            });
        });
    }
}
