pub const NAME: &str = env!("CARGO_PKG_NAME");
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const COMMIT: &str = env!("MILSI_COMMIT");
pub const DATE: &str = env!("MILSI_DATE");

pub const REPOSITORY: &str = "MilsiOS/milsi";
pub const RELEASES_API: &str = "https://api.github.com/repos/MilsiOS/milsi/releases/latest";
pub const RELEASES_BASE_URL: &str = "https://github.com/MilsiOS/milsi/releases";
pub const RELEASE_ASSET_PREFIX: &str = "milsi";
pub const UPDATE_USER_AGENT: &str = "milsi-self-update";
pub const SETUP_USER_AGENT: &str = "milsi-setup";

pub const SETUP_NAME: &str = "milsi-setup";
pub const INSTALL_DIR: &str = ".milsi";

pub const DEFAULT_EDITION: &str = "2026";
pub const SUPPORTED_EDITIONS: &[&str] = &["2026"];
pub const DEFAULT_PROJECT_VERSION: &str = VERSION;

pub const MANIFEST_FILE: &str = "milsi.yaml";
pub const ENTRY_FILE: &str = "src/main.mls";
pub const TARGET_DIR: &str = "target";
