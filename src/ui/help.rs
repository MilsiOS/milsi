use clap::builder::styling::{AnsiColor, Effects, Styles};

pub const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Yellow.on_default())
    .placeholder(AnsiColor::BrightWhite.on_default())
    .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
    .valid(AnsiColor::Yellow.on_default())
    .invalid(AnsiColor::Red.on_default());
