//! Static build info for 2Caudio Kaleidoscope.

pub const BUILD_VERSION: &str  = "v1.4.10";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "a84082e4bd4b";
pub const BUILD_TIMESTAMP: u64 = 1759085898;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "2Caudio Kaleidoscope", BUILD_VERSION, BUILD_CHANNEL)
}
