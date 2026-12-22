use anstyle::RgbColor;
use clap::builder::styling::{AnsiColor, Color, Effects, Styles};

pub const STYLES: Styles = Styles::styled()
    .header(AnsiColor::BrightWhite.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::BrightWhite.on_default().effects(Effects::BOLD))
    .literal(Color::Rgb(RgbColor(255, 165, 0)).on_default())
    .placeholder(AnsiColor::BrightBlack.on_default())
    .error(AnsiColor::Red.on_default().effects(Effects::BOLD))
    .valid(AnsiColor::Yellow.on_default())
    .invalid(AnsiColor::Red.on_default());
