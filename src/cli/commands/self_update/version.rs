pub use crate::config::data::VERSION as CURRENT_VERSION;

pub fn from_tag(tag: &str) -> &str {
    tag.strip_prefix('v').unwrap_or(tag)
}
