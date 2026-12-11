use anyhow::Result;
use dialoguer::{Confirm, Input, Select, theme::ColorfulTheme};

use crate::{commands, store::Store, theme};

pub fn print_list(store: &Store) {
    if store.aliases.is_empty() {
        println!(
            "{}",
            theme::muted("No aliases yet. Try: alfred-alias add ll as ls -alF")
        );
        return;
    }
    let width = store.aliases.keys().map(|k| k.len()).max().unwrap_or(0);
    println!(
        "{}",
        theme::muted(format!("{} aliases", store.aliases.len()))
    );
    for (name, cmd) in &store.aliases {
        let padded = format!("{name:<width$}");
        println!(
            "  {}  {}  {}",
            theme::accent(padded),
            theme::muted("→"),
            theme::value(cmd)
        );
    }
}

/// The interactive menu, shown when you run `alfred-alias` with no arguments.
pub fn menu() -> Result<()> {
    theme::banner();
    let items = [
        "List aliases",
        "Add alias",
        "Edit alias",
        "Delete alias",
        "Change accent color",
        "Quit",
    ];

    loop {
        // Re-read the saved accent each time around so changing it in the
        // menu updates the next prompt immediately.
        let prompt_theme = theme::interactive();
        let choice = Select::with_theme(&prompt_theme)
            .with_prompt("alfred-alias")
            .items(items)
            .default(0)
            .interact()?;

        let result = match choice {
            0 => commands::list(),
            1 => add_flow(&prompt_theme),
            2 => edit_flow(&prompt_theme),
            3 => delete_flow(&prompt_theme),
            4 => theme::set_color(None),
            _ => {
                theme::farewell();
                return Ok(());
            }
        };

        // A mistake shouldn't kill the menu, so show it and keep going
        if let Err(e) = result {
            eprintln!("{} {e}", theme::error_label());
        }
        println!();
    }
}

fn add_flow(theme: &ColorfulTheme) -> Result<()> {
    let name: String = Input::with_theme(theme)
        .with_prompt("Alias name")
        .interact_text()?;
    let command: String = Input::with_theme(theme)
        .with_prompt("Command")
        .interact_text()?;
    commands::add(&name, &command)
}

fn edit_flow(theme: &ColorfulTheme) -> Result<()> {
    let store = Store::load()?;
    let Some(name) = pick(theme, &store, "Which alias?")? else {
        return Ok(());
    };
    let old = store.aliases[&name].clone();
    let command: String = Input::with_theme(theme)
        .with_prompt("New command")
        .with_initial_text(old)
        .interact_text()?;
    commands::edit(&name, &command)
}

fn delete_flow(theme: &ColorfulTheme) -> Result<()> {
    let store = Store::load()?;
    let Some(name) = pick(theme, &store, "Delete which alias?")? else {
        return Ok(());
    };
    let sure = Confirm::with_theme(theme)
        .with_prompt(format!("Delete `{name}`?"))
        .default(false)
        .interact()?;
    if sure {
        commands::remove(&name)?;
    }
    Ok(())
}

/// Let the user choose an existing alias from a list.
fn pick(theme: &ColorfulTheme, store: &Store, prompt: &str) -> Result<Option<String>> {
    let names: Vec<&String> = store.aliases.keys().collect();
    if names.is_empty() {
        println!("{}", theme::muted("No aliases yet."));
        return Ok(None);
    }
    let i = Select::with_theme(theme)
        .with_prompt(prompt)
        .items(&names)
        .interact()?;
    Ok(Some(names[i].clone()))
}
