use anyhow::{Context, Result};
use clap::ValueEnum;
use colored::{Color, ColoredString, Colorize};
use dialoguer::{Select, theme::ColorfulTheme};
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};

#[derive(Clone, Copy, Debug, Default, Deserialize, PartialEq, Serialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
#[value(rename_all = "lowercase")]
pub enum AccentColor {
    /// Batman's gold-on-dark accent palette.
    #[default]
    Batman,
    Cyan,
    Green,
    Magenta,
    Blue,
    Red,
    White,
}

impl AccentColor {
    const OPTIONS: [Self; 7] = [
        Self::Batman,
        Self::Cyan,
        Self::Green,
        Self::Magenta,
        Self::Blue,
        Self::Red,
        Self::White,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Batman => "batman",
            Self::Cyan => "cyan",
            Self::Green => "green",
            Self::Magenta => "magenta",
            Self::Blue => "blue",
            Self::Red => "red",
            Self::White => "white",
        }
    }

    fn colored(self) -> Color {
        match self {
            Self::Batman => Color::BrightYellow,
            Self::Cyan => Color::Cyan,
            Self::Green => Color::Green,
            Self::Magenta => Color::Magenta,
            Self::Blue => Color::Blue,
            Self::Red => Color::Red,
            Self::White => Color::White,
        }
    }
}

fn console_style(color: AccentColor) -> console::Style {
    match color {
        AccentColor::Batman => console::Style::new().for_stderr().yellow().bright(),
        AccentColor::Cyan => console::Style::new().for_stderr().cyan(),
        AccentColor::Green => console::Style::new().for_stderr().green(),
        AccentColor::Magenta => console::Style::new().for_stderr().magenta(),
        AccentColor::Blue => console::Style::new().for_stderr().blue(),
        AccentColor::Red => console::Style::new().for_stderr().red(),
        AccentColor::White => console::Style::new().for_stderr().white(),
    }
}

fn console_text(text: &str, color: AccentColor) -> console::StyledObject<String> {
    console_style(color).apply_to(text.to_string())
}

#[derive(Deserialize, Serialize)]
struct ThemeConfig {
    accent: AccentColor,
}

fn config_path() -> Result<PathBuf> {
    let dir = dirs::config_dir().context("could not find your config directory")?;
    Ok(dir.join("alfred-alias").join("theme.json"))
}

fn load_accent() -> AccentColor {
    config_path()
        .ok()
        .and_then(|path| fs::read(path).ok())
        .and_then(|bytes| serde_json::from_slice::<ThemeConfig>(&bytes).ok())
        .map(|config| config.accent)
        .unwrap_or_default()
}

fn save_accent(accent: AccentColor) -> Result<()> {
    let path = config_path()?;
    fs::create_dir_all(path.parent().context("invalid theme config path")?)?;
    fs::write(path, serde_json::to_vec_pretty(&ThemeConfig { accent })?)?;
    Ok(())
}

/// Set an accent directly, or open the color picker when no color is supplied.
pub fn set_color(color: Option<AccentColor>) -> Result<()> {
    let selected_color = match color {
        Some(color) => color,
        None => {
            let options = AccentColor::OPTIONS.map(AccentColor::name);
            let current = load_accent();
            let selected = Select::with_theme(&interactive())
                .with_prompt("Choose your accent color")
                .items(options)
                .default(
                    AccentColor::OPTIONS
                        .iter()
                        .position(|color| *color == current)
                        .unwrap_or(0),
                )
                .interact()?;
            AccentColor::OPTIONS[selected]
        }
    };
    save_accent(selected_color)?;
    println!(
        "{} Accent color set to {}.",
        success_label(),
        accent(selected_color.name())
    );
    Ok(())
}

/// Gold accents inspired by a dark Gotham terminal. The terminal controls the
/// background so the UI remains legible with either light or dark themes.
pub fn accent(text: impl Into<String>) -> ColoredString {
    text.into().color(load_accent().colored()).bold()
}

pub fn muted(text: impl Into<String>) -> ColoredString {
    text.into().dimmed()
}

pub fn value(text: impl Into<String>) -> ColoredString {
    text.into().bright_white()
}

pub fn success_label() -> ColoredString {
    "[OK]".color(load_accent().colored()).bold()
}

pub fn error_label() -> ColoredString {
    "[ERROR]".red().bold()
}

pub fn interactive() -> ColorfulTheme {
    let accent_color = load_accent();
    ColorfulTheme {
        prompt_style: console_style(accent_color).bold(),
        prompt_prefix: console_text("BAT", accent_color).bold(),
        prompt_suffix: console_text("›", accent_color),
        success_prefix: console_text("[OK]", accent_color).bold(),
        success_suffix: console::style("•".to_string()).for_stderr().dim(),
        error_prefix: console::style("[!]".to_string()).for_stderr().red().bold(),
        error_style: console::Style::new().for_stderr().red(),
        hint_style: console::Style::new().for_stderr().dim(),
        values_style: console_style(accent_color).bold(),
        active_item_style: console_style(accent_color).bold(),
        inactive_item_style: console::Style::new().for_stderr().dim(),
        active_item_prefix: console_text("▶", accent_color).bold(),
        inactive_item_prefix: console::style(" ".to_string()).for_stderr().dim(),
        checked_item_prefix: console_text("[x]", accent_color).bold(),
        unchecked_item_prefix: console::style("[ ]".to_string()).for_stderr().dim(),
        picked_item_prefix: console_text("▶", accent_color).bold(),
        unpicked_item_prefix: console::style(" ".to_string()).for_stderr().dim(),
        ..ColorfulTheme::default()
    }
}

pub fn banner() {
    println!("{}", accent("╭──────────────────────────────────────╮"));
    println!(
        "{} {} {}",
        accent("│  ALFRED-ALIAS  •"),
        "BATCAVE CONTROL".red().bold(),
        accent("│")
    );
    println!("{}", accent("╰──────────────────────────────────────╯"));
}

pub fn farewell() {
    println!();
    println!("    {}", accent("B Y E"));
    println!("    {}", "P E O P L E   O F   G O T H A M".red().bold());
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn color_names_match_cli_choices() {
        assert_eq!(AccentColor::Batman.name(), "batman");
        assert_eq!(AccentColor::OPTIONS.len(), 7);
    }
}
