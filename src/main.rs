mod cli;
mod commands;
mod shell;
mod store;
mod theme;
mod ui;
mod update;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Cmd};

fn main() {
    if let Err(e) = run() {
        eprintln!("{} {e:#}", theme::error_label());
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let command = Cli::parse().command;
    let is_init = matches!(&command, Some(Cmd::Init { .. } | Cmd::Update { .. }));
    let result = match command {
        None => ui::menu(),
        Some(Cmd::Add { name, command }) => commands::add(&name, &join(command)),
        Some(Cmd::List) => commands::list(),
        Some(Cmd::Edit { name, command }) => commands::edit(&name, &join(command)),
        Some(Cmd::Remove { name }) => commands::remove(&name),
        Some(Cmd::Setup { shell }) => commands::setup(shell),
        Some(Cmd::Init { shell }) => commands::init(shell),
        Some(Cmd::Update {
            check,
            yes,
            version,
        }) => update::run(check, yes, version.as_deref()),
        Some(Cmd::Theme { color }) => theme::set_color(color),
    };
    if !is_init && result.is_ok() {
        update::maybe_notify();
    }
    result
}

/// Join the words and drop an optional leading "as":  ["as", "ls", "-alF"] -> "ls -alF"
fn join(words: Vec<String>) -> String {
    let words = if words.first().map(String::as_str) == Some("as") {
        &words[1..]
    } else {
        &words[..]
    };
    words.join(" ")
}
