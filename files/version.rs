//! Static build info for Privateinternetaccess Pro.

pub const BUILD_VERSION: &str  = "v2.7.11";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "71ed0b58a097";
pub const BUILD_TIMESTAMP: u64 = 1724884452;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Privateinternetaccess Pro", BUILD_VERSION, BUILD_CHANNEL)
}
