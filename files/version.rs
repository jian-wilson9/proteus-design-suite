//! Static build info for Proteus Design Suite.

pub const BUILD_VERSION: &str  = "v1.2.29";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "e420b301f4f6";
pub const BUILD_TIMESTAMP: u64 = 1754674882;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Proteus Design Suite", BUILD_VERSION, BUILD_CHANNEL)
}
