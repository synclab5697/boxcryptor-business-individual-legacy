//! Static build info for Boxcryptor Business Individual Legacy.

pub const BUILD_VERSION: &str  = "v4.0.10";
pub const BUILD_CHANNEL: &str  = "lts";
pub const BUILD_COMMIT: &str   = "f71ea0ab4bd7";
pub const BUILD_TIMESTAMP: u64 = 1708535350;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Boxcryptor Business Individual Legacy", BUILD_VERSION, BUILD_CHANNEL)
}
