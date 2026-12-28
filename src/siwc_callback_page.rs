// SPDX-License-Identifier: AGPL-3.0-only
//! Static, self-contained presentation for the loopback OAuth callback.
//! Only the two-state result and a supported language reach this renderer.
//! Request targets, OAuth values, account data and diagnostics never do.

const TEMPLATE: &str = include_str!("siwc_callback_page.html");
const ORIGINAL_LOGO: &str = include_str!("../qt-desktop/assets/wapititune.svg");

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Language {
    French,
    English,
}

impl Language {
    pub(super) fn from_locale(locale: &str) -> Self {
        let base = locale.split(['_', '-']).next().unwrap_or_default();
        if base.eq_ignore_ascii_case("fr") { Self::French } else { Self::English }
    }
    pub(super) fn code(self) -> &'static str {
        match self { Self::French => "fr", Self::English => "en" }
    }
}

pub(super) fn render(language: Language, received: bool) -> String {
    let (badge, title, message, next, hint, footer) = match (language, received) {
        (Language::French, true) => (
            "Réponse reçue",
            "Réponse d’autorisation reçue",
            "Revenez dans Wapititune pour terminer la validation. La connexion au compte n’est pas encore confirmée.",
            "Retournez dans Wapititune",
            "Vous pouvez fermer cet onglet. L’application vous indiquera le résultat de la validation.",
            "Autorisation locale · Aucun identifiant affiché",
        ),
        (Language::French, false) => (
            "Autorisation non terminée",
            "L’autorisation n’a pas abouti",
            "Revenez dans Wapititune pour consulter le résultat et recommencer si nécessaire.",
            "Retournez dans Wapititune",
            "Vous pouvez fermer cet onglet. Aucun compte n’est déclaré connecté par cette page.",
            "Autorisation locale · Aucun identifiant affiché",
        ),
        (Language::English, true) => (
            "Response received",
            "Authorization response received",
            "Return to Wapititune to finish validation. Your account connection has not yet been confirmed.",
            "Return to Wapititune",
            "You can close this tab. The app will tell you the result of validation.",
            "Local authorization · No credentials displayed",
        ),
        (Language::English, false) => (
            "Authorization incomplete",
            "Authorization not completed",
            "Return to Wapititune to review the result and try again if needed.",
            "Return to Wapititune",
            "You can close this tab. This page does not report any account as connected.",
            "Local authorization · No credentials displayed",
        ),
    };
    // Embed the existing, original application SVG (no URL or external assets).
    // Discard the XML declaration before embedding it within HTML.
    let logo = ORIGINAL_LOGO.find("<svg").map(|start| &ORIGINAL_LOGO[start..]).unwrap_or("");
    TEMPLATE.replace("{{LANG}}", language.code())
        .replace("{{STATE}}", if received { "received" } else { "incomplete" })
        .replace("{{BADGE}}", badge)
        .replace("{{TITLE}}", title)
        .replace("{{MESSAGE}}", message)
        .replace("{{NEXT}}", next)
        .replace("{{HINT}}", hint)
        .replace("{{FOOTER}}", footer)
        .replace("{{LOGO}}", logo)
}
