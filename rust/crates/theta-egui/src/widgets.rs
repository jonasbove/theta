//! Small shared pieces, so every screen labels inputs and reports errors the same way.

use theta_client::ApiError;

use crate::i18n::{Key, Lang, t};

/// A visible label above a single-line input, tied to it for screen readers
/// (AccessKit `labelled_by`) rather than relying on placement alone.
pub fn labelled_text(ui: &mut egui::Ui, label: &str, edit: egui::TextEdit<'_>) -> egui::Response {
    let label = ui.label(label);
    ui.add(edit.desired_width(f32::INFINITY))
        .labelled_by(label.id)
}

/// An error line. The "Fejl:" prefix carries the meaning; colour only reinforces it.
pub fn error_line(ui: &mut egui::Ui, lang: Lang, message: &str) {
    let text = format!("{} {message}", t(lang, Key::ErrorPrefix));
    ui.colored_label(ui.visuals().error_fg_color, text);
}

/// A spinner with its meaning spelled out next to it.
pub fn busy_line(ui: &mut egui::Ui, text: &str) {
    ui.horizontal(|ui| {
        ui.spinner();
        ui.label(text);
    });
}

/// The server's message is already localized; only transport failures need our own words.
pub fn error_text(lang: Lang, error: &ApiError) -> String {
    match error {
        ApiError::Api { code, message, .. } => format!("{message} [{code}]"),
        ApiError::Network(detail) => format!("{} ({detail})", t(lang, Key::NetworkError)),
        ApiError::Decode { status, .. } => {
            format!("{} (HTTP {status})", t(lang, Key::UnexpectedResponse))
        }
    }
}

pub fn enter_pressed(ui: &egui::Ui, response: &egui::Response) -> bool {
    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_errors_show_the_server_message_and_code() {
        let error = ApiError::Api {
            status: 404,
            code: "notFound".into(),
            message: "Blev ikke fundet.".into(),
            fields: vec![],
            retry_after: None,
            request_id: "req_1".into(),
        };
        assert_eq!(error_text(Lang::Da, &error), "Blev ikke fundet. [notFound]");
    }

    #[test]
    fn transport_errors_use_our_own_localized_words() {
        let error = ApiError::Network("connection refused".into());
        assert!(error_text(Lang::En, &error).starts_with("Could not reach the server."));
        assert!(error_text(Lang::Da, &error).starts_with("Kunne ikke få forbindelse"));
    }
}
