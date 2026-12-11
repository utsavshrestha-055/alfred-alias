use anyhow::{Result, bail};
use clap::ValueEnum;
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

#[derive(Clone, Copy, ValueEnum)]
pub enum Shell {
    Bash,
    Zsh,
    Fish,
    Powershell,
}

impl Shell {
    pub fn name(self) -> &'static str {
        match self {
            Shell::Bash => "bash",
            Shell::Zsh => "zsh",
            Shell::Fish => "fish",
            Shell::Powershell => "powershell",
        }
    }

    /// Guess the user's shell from the environment.
    pub fn detect() -> Result<Shell> {
        if cfg!(windows) {
            return Ok(Shell::Powershell);
        }
        let shell = std::env::var("SHELL").unwrap_or_default();
        match shell.rsplit('/').next().unwrap_or("") {
            "zsh" => Ok(Shell::Zsh),
            "bash" => Ok(Shell::Bash),
            "fish" => Ok(Shell::Fish),
            other => bail!(
                "unsupported shell `{other}`. Try: alfred-alias setup <bash|zsh|fish|powershell>"
            ),
        }
    }

    /// Startup files for this shell.
    /// On Windows, PowerShell 7+ and Windows PowerShell 5.1 use different profile paths,
    /// so we configure both to avoid aliases disappearing across PowerShell hosts.
    /// (On macOS, bash users may want ~/.bash_profile instead.)
    pub fn rc_files(self) -> Option<Vec<PathBuf>> {
        let home = dirs::home_dir()?;
        Some(match self {
            Shell::Zsh => vec![home.join(".zshrc")],
            Shell::Bash => vec![home.join(".bashrc")],
            Shell::Fish => vec![home.join(".config/fish/config.fish")],
            Shell::Powershell if cfg!(windows) => {
                let docs = dirs::document_dir()?;
                powershell_windows_profiles(&docs).to_vec()
            }
            Shell::Powershell => {
                vec![home.join(".config/powershell/Microsoft.PowerShell_profile.ps1")]
            }
        })
    }

    /// The single line we add to the startup file.
    pub fn init_line(self) -> &'static str {
        match self {
            Shell::Zsh => r#"eval "$(alfred-alias init zsh)""#,
            Shell::Bash => r#"eval "$(alfred-alias init bash)""#,
            Shell::Fish => "alfred-alias init fish | source",
            Shell::Powershell => "alfred-alias init powershell | Out-String | Invoke-Expression",
        }
    }

    /// A tiny wrapper so aliases reload right after every alfred-alias command.
    pub fn wrapper(self) -> String {
        match self {
            Shell::Bash | Shell::Zsh => format!(
                r#"alfred-alias() {{
  command alfred-alias "$@" || return $?
  case "$1" in rm|remove) unalias "$2" 2>/dev/null ;; esac
  eval "$(command alfred-alias init {})"
}}
"#,
                self.name()
            ),
            Shell::Fish => "function alfred-alias\n    command alfred-alias $argv; or return $status\n    command alfred-alias init fish | source\nend\n".to_string(),
            Shell::Powershell => String::new(), // exercise for later!
        }
    }

    /// Turn our aliases into code this shell understands.
    pub fn render(self, aliases: &BTreeMap<String, String>) -> String {
        let mut out = String::new();
        for (name, cmd) in aliases {
            let line = match self {
                Shell::Bash | Shell::Zsh => {
                    format!("alias {name}='{}'\n", cmd.replace('\'', r"'\''"))
                }
                Shell::Fish => format!(
                    "alias {name} '{}'\n",
                    cmd.replace('\\', r"\\").replace('\'', r"\'")
                ),
                // PowerShell aliases can't carry arguments, so we use functions
                Shell::Powershell => format!("function global:{name} {{ {cmd} @args }}\n"),
            };
            out.push_str(&line);
        }
        out
    }
}

fn powershell_windows_profiles(docs: &Path) -> [PathBuf; 2] {
    [
        // PowerShell 7+
        docs.join("PowerShell")
            .join("Microsoft.PowerShell_profile.ps1"),
        // Windows PowerShell 5.1
        docs.join("WindowsPowerShell")
            .join("Microsoft.PowerShell_profile.ps1"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_single_quotes_for_zsh() {
        let mut m = BTreeMap::new();
        m.insert("hi".to_string(), "echo 'yo'".to_string());
        assert_eq!(Shell::Zsh.render(&m), "alias hi='echo '\\''yo'\\'''\n");
    }

    #[test]
    fn windows_powershell_profiles_cover_both_5_1_and_7() {
        let docs = Path::new("/Users/example/Documents");
        let profiles = powershell_windows_profiles(docs);
        assert_eq!(
            profiles[0],
            docs.join("PowerShell")
                .join("Microsoft.PowerShell_profile.ps1")
        );
        assert_eq!(
            profiles[1],
            docs.join("WindowsPowerShell")
                .join("Microsoft.PowerShell_profile.ps1")
        );
    }
}
