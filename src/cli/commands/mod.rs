pub mod build;
mod check;
mod clean;
mod common;
mod doc;
mod fmt;
mod new;
mod run;
mod self_update;

pub use build::execute as build;
pub use check::execute as check;
pub use clean::execute as clean;
pub use doc::execute as doc;
pub use fmt::execute as fmt;
pub use new::execute as new;
pub use run::execute as run;
pub use self_update::execute as self_update;
