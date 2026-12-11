use clap::{Parser, Subcommand};

use crate::{shell::Shell, theme::AccentColor};

#[derive(Parser)]
#[command(
    name = "alfred-alias",
    version,
    about = "Manage shell aliases for bash, zsh, fish and PowerShell.\nRun with no arguments for an interactive menu."
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Cmd>,
}

#[derive(Subcommand)]
pub enum Cmd {
    /// Add an alias, e.g.  alfred-alias add ll as ls -alF
    Add {
        /// Alias name
        name: String,
        /// The command (an optional leading "as" is ignored)
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Show all aliases
    #[command(visible_alias = "ls")]
    List,
    /// Change an existing alias
    Edit {
        name: String,
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        command: Vec<String>,
    },
    /// Delete an alias
    #[command(visible_alias = "rm")]
    Remove { name: String },
    /// One-time setup: connect alfred-alias to your shell
    Setup {
        /// bash, zsh, fish or powershell (auto-detected if omitted)
        shell: Option<Shell>,
    },
    /// Print shell code for your aliases (used by your shell's startup file)
    #[command(hide = true)]
    Init { shell: Shell },
    /// Check for or install an update
    Update {
        /// Only report whether an update exists
        #[arg(long)]
        check: bool,
        /// Skip confirmation
        #[arg(short, long)]
        yes: bool,
        /// Install a specific version (for example 0.2.0)
        #[arg(long)]
        version: Option<String>,
    },
    /// Choose a persistent command-line accent color
    Theme {
        /// batman, cyan, green, magenta, blue, red, or white
        color: Option<AccentColor>,
    },
}
