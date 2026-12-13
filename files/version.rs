//! Static build info for Unfiltered Audio Dent 2.

pub const BUILD_VERSION: &str  = "v2.3.16";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "1953a686b903";
pub const BUILD_TIMESTAMP: u64 = 1793196431;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Unfiltered Audio Dent 2", BUILD_VERSION, BUILD_CHANNEL)
}
