use anyhow::{Context, Result, ensure};
use std::{fs, io::Write};

use crate::{
    shell::Shell,
    store::{Store, validate_name},
    theme, ui,
};

pub fn list() -> Result<()> {
    let store = Store::load()?;
    ui::print_list(&store);
    Ok(())
}

pub fn add(name: &str, command: &str) -> Result<()> {
    validate_name(name)?;
    ensure!(!command.trim().is_empty(), "the command can't be empty");
    let mut store = Store::load()?;
    ensure!(
        !store.aliases.contains_key(name),
        "`{name}` already exists. Use `alfred-alias edit {name} ...` to change it"
    );
    store.aliases.insert(name.to_string(), command.to_string());
    store.save()?;
    println!(
        "{} {} → {}",
        theme::success_label(),
        theme::accent(name),
        theme::value(command)
    );
    Ok(())
}

pub fn edit(name: &str, command: &str) -> Result<()> {
    ensure!(!command.trim().is_empty(), "the command can't be empty");
    let mut store = Store::load()?;
    let entry = store
        .aliases
        .get_mut(name)
        .with_context(|| format!("no alias named `{name}`"))?;
    *entry = command.to_string();
    store.save()?;
    println!(
        "{} {} → {}",
        theme::success_label(),
        theme::accent(name),
        theme::value(command)
    );
    Ok(())
}

pub fn remove(name: &str) -> Result<()> {
    let mut store = Store::load()?;
    store
        .aliases
        .remove(name)
        .with_context(|| format!("no alias named `{name}`"))?;
    store.save()?;
    println!("{} {}", theme::success_label(), theme::accent(name));
    Ok(())
}

/// Print the code a shell should run at startup (used by `eval "$(alfred-alias init zsh)"`).
pub fn init(shell: Shell) -> Result<()> {
    let store = Store::load()?;
    print!("{}", shell.wrapper());
    print!("{}", shell.render(&store.aliases));
    Ok(())
}

/// One-time setup: add the init line to the shell's startup file(s).
pub fn setup(shell: Option<Shell>) -> Result<()> {
    let shell = match shell {
        Some(s) => s,
        None => Shell::detect()?,
    };
    let targets = shell
        .rc_files()
        .context("could not locate your shell config file")?;
    let line = shell.init_line();
    let mut added_any = false;

    for rc in &targets {
        let existing = fs::read_to_string(rc).unwrap_or_default();
        if existing.contains(line) {
            println!(
                "{} already set up in {}",
                theme::success_label(),
                theme::accent(rc.display().to_string())
            );
            continue;
        }

        if let Some(dir) = rc.parent() {
            fs::create_dir_all(dir)?;
        }
        let mut file = fs::OpenOptions::new().create(true).append(true).open(rc)?;
        writeln!(file, "\n# added by alfred-alias\n{line}")?;

        println!(
            "{} added to {}",
            theme::success_label(),
            theme::accent(rc.display().to_string())
        );
        added_any = true;
    }

    if added_any {
        if matches!(shell, Shell::Powershell) {
            println!(
                "{}",
                theme::muted("Run `. $PROFILE` or open a new PowerShell window to activate it.")
            );
        } else {
            println!("{}", theme::muted("Open a new terminal to activate it."));
        }
    }
    Ok(())
}
