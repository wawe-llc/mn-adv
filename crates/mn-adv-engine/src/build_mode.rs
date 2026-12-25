//! Build-mode switches for the mn-adv engine.

#[derive(bevy::prelude::Resource)]
pub struct SteamStatus {
    pub initialized: bool,
    pub read_only: bool,
}

pub const fn is_demo() -> bool {
    cfg!(feature = "demo") || crate::model::project_demo_mode()
}

pub const fn test_menu_enabled() -> bool {
    cfg!(feature = "test-menu") && !cfg!(feature = "demo")
}

pub const fn apple_store_iap_enabled() -> bool {
    cfg!(any(target_os = "ios", feature = "mac-app-store"))
}

pub const fn live2d_settings_enabled() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
}

pub const fn iap_paywall_enabled() -> bool {
    cfg!(feature = "iap-paywall")
        || cfg!(any(target_os = "android", target_os = "ios", feature = "mac-app-store"))
}

pub const fn character_mouth_animation_enabled() -> bool {
    false
}

pub fn is_steam_deck() -> bool {
    std::env::var("SteamDeck").is_ok_and(|v| v == "1")
        || std::env::var("STEAM_DECK").is_ok_and(|v| v == "1")
}

pub fn desktop_display_settings_enabled() -> bool {
    !cfg!(any(target_os = "android", target_os = "ios"))
}

pub const fn save_directory() -> &'static str {
    if cfg!(feature = "steam-demo") {
        "mn-adv-steam-demo"
    } else if cfg!(feature = "demo") {
        "mn-adv-demo"
    } else {
        crate::model::project_save_dir()
    }
}

pub const fn window_title() -> &'static str {
    crate::model::project_title()
}

pub const fn project_iap_product_id() -> &'static str {
    crate::model::project_iap_product_id()
}

pub const fn project_store_url() -> &'static str {
    crate::model::project_store_url()
}

pub const fn external_store_url_enabled() -> bool {
    !cfg!(any(
        target_os = "android",
        target_os = "ios",
        feature = "mac-app-store"
    ))
}

pub fn is_valid_external_url(url: &str) -> bool {
    (url.starts_with("https://") || url.starts_with("http://"))
        && url.len() > 8
        && !url.chars().any(|ch| ch.is_whitespace() || ch.is_control())
}

pub fn open_external_url(url: &str) -> bool {
    let url = url.trim();
    if !is_valid_external_url(url) {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        return web_sys::window()
            .and_then(|w| w.open_with_url_and_target(url, "_blank").ok())
            .is_some();
    }
    #[cfg(target_os = "windows")]
    {
        return std::process::Command::new("rundll32.exe")
            .args(["url.dll,FileProtocolHandler", url])
            .spawn()
            .is_ok();
    }
    #[cfg(target_os = "macos")]
    {
        return std::process::Command::new("open").arg(url).spawn().is_ok();
    }
    #[cfg(all(
        unix,
        not(any(target_os = "macos", target_os = "ios", target_os = "android"))
    ))]
    {
        return std::process::Command::new("xdg-open")
            .arg(url)
            .spawn()
            .is_ok();
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = url;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_url_validation_accepts_only_clean_http_urls() {
        assert!(is_valid_external_url("https://example.com/app/12345/"));
        assert!(is_valid_external_url("http://example.com"));
        assert!(!is_valid_external_url(""));
        assert!(!is_valid_external_url("https://"));
        assert!(!is_valid_external_url("javascript:alert(1)"));
        assert!(!is_valid_external_url("file:///etc/passwd"));
        assert!(!is_valid_external_url("https://example.com/has space"));
        assert!(!is_valid_external_url("https://example.com/\nnewline"));
    }

    #[test]
    fn configured_store_url_is_empty_or_valid() {
        let url = project_store_url();
        assert!(url.is_empty() || is_valid_external_url(url), "invalid store_url: {url:?}");
    }
}
