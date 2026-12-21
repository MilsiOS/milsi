pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn from_tag(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or(tag)
}
