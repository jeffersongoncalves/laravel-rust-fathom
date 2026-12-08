//! Fathom Analytics script for Laravel for Rust, configured from the database.
//!
//! [`FathomSettings`] is stored with
//! [laravel-rust-settings](https://github.com/jeffersongoncalves/laravel-rust-settings) in the
//! same `fathom` group as the PHP package. [`render`] returns the HTML for your layout.

#[allow(unused_imports)]
use laravel_rust_settings::Settings;
use serde::{Deserialize, Serialize};

/// HTML-escape text for content and quoted attributes.
#[allow(dead_code)]
fn e(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// A JSON value safe inside a `<script>` (Laravel's `Js::from` / `@json` with the HEX flags).
#[allow(dead_code)]
fn js(value: impl Serialize) -> String {
    serde_json::to_string(&value)
        .unwrap_or_default()
        .replace('<', "\\u003C")
        .replace('>', "\\u003E")
        .replace('&', "\\u0026")
        .replace('\'', "\\u0027")
}

#[allow(dead_code)]
fn nonce_attribute(nonce: Option<&str>) -> String {
    nonce.map_or_else(String::new, |nonce| format!(" nonce=\"{}\"", e(nonce)))
}

/// The `fathom` settings group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FathomSettings {
    /// Fathom site ID. Empty = no script.
    pub website_id: Option<String>,
    /// `false` adds `data-canonical="false"`.
    pub canonical: bool,
    /// Automatic pageview tracking (`data-auto-track`).
    pub auto: bool,
    /// SPA mode (`auto`, `history`, `hash`).
    pub spa: Option<String>,
    /// `data-honor-dnt="true"`.
    pub honor_dnt: Option<bool>,
}

impl Default for FathomSettings {
    fn default() -> Self {
        Self {
            website_id: None,
            canonical: true,
            auto: true,
            spa: None,
            honor_dnt: None,
        }
    }
}

impl Settings for FathomSettings {
    const GROUP: &'static str = "fathom";
}

/// The Fathom `<script>`, or `""` without a site ID.
#[must_use]
pub fn script(settings: &FathomSettings, nonce: Option<&str>) -> String {
    let Some(site) = settings.website_id.as_deref().filter(|id| !id.is_empty()) else {
        return String::new();
    };
    let mut attributes = format!(" data-site=\"{}\"", e(site));
    if !settings.canonical {
        attributes.push_str(" data-canonical=\"false\"");
    }
    if let Some(spa) = settings.spa.as_deref().filter(|spa| !spa.is_empty()) {
        attributes.push_str(&format!(" data-spa=\"{}\"", e(spa)));
    }
    if settings.honor_dnt == Some(true) {
        attributes.push_str(" data-honor-dnt=\"true\"");
    }
    format!(
        "<script{} src=\"https://cdn.usefathom.com/script.js\" defer{attributes} data-auto-track=\"{}\"></script>",
        nonce_attribute(nonce),
        settings.auto
    )
}

/// [`script`] with the stored settings and the request's CSP nonce
/// (`laravel::view::csp_nonce`, set by e.g. laravel-rust-security-headers).
///
/// # Errors
///
/// When the settings can't be read.
pub async fn render() -> laravel::Result<String> {
    let settings = laravel_rust_settings::get::<FathomSettings>().await?;
    Ok(script(&settings, laravel::view::csp_nonce().as_deref()))
}
