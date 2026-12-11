# alfred-alias

> *"I was busy saving Gotham City, and by the time I got back, typing out long commands had become tedious, and configuring aliases by hand was a real pain in the ass. So I built a tool to handle it, for me and the people of Gotham."*

Manage your terminal shortcuts (aliases) from one simple tool, and load them automatically every time you open your terminal.

[![CI](https://github.com/utsavshrestha-055/alfred-alias/actions/workflows/ci.yml/badge.svg)](https://github.com/utsavshrestha-055/alfred-alias/actions/workflows/ci.yml)
[![Latest release](https://img.shields.io/github/v/release/utsavshrestha-055/alfred-alias)](https://github.com/utsavshrestha-055/alfred-alias/releases)
[![License](https://img.shields.io/github/license/utsavshrestha-055/alfred-alias)](LICENSE)


Instead of editing hidden shell config files by hand every time you want a shortcut like `ll` for `ls -alF`, `alfred-alias` stores your shortcuts in one portable JSON file and connects them to **bash**, **zsh**, **fish**, and **PowerShell**.

The CLI uses a dark Gotham-inspired color palette by default (you can switch colors anytime with `alfred-alias theme`).

---

## Table of Contents

1. [What you need to know (2 steps)](#what-you-need-to-know-2-steps)
2. [Step 1: Install](#step-1-install)
   - [macOS (Apple Silicon & Intel)](#macos-apple-silicon--intel)
   - [Linux (x86_64 & ARM64)](#linux-x86_64--arm64)
   - [Windows (PowerShell)](#windows-powershell)
   - [Manual download or build from source](#manual-download-or-build-from-source)
3. [Step 2: Set up your shell (one-time)](#step-2-set-up-your-shell-one-time)
4. [Quick start & everyday use](#quick-start--everyday-use)
5. [Updating](#updating)
6. [Where your files are stored](#where-your-files-are-stored)
7. [Uninstall (all systems)](#uninstall-all-systems)
8. [Verify & debug profile loading](#verify--debug-profile-loading)
9. [Troubleshooting](#troubleshooting)
10. [Contributing & License](#contributing--license)

---

## What you need to know (2 steps)

Getting started takes two quick steps:

1. **Install** the `alfred-alias` program onto your computer.
2. **Run `alfred-alias setup`** once so your terminal knows to load your aliases when it opens.

---

## Step 1: Install

### macOS (Apple Silicon & Intel)

Open the **Terminal** app and run:

```sh
curl -fsSL https://raw.githubusercontent.com/utsavshrestha-055/alfred-alias/main/install.sh | sh
```

This downloads the macOS binary for your chip (M1/M2/M3/M4 or Intel), verifies its SHA-256 checksum, and puts it in `~/.local/bin/alfred-alias`.

**If your terminal later says `command not found: alfred-alias`:**
`~/.local/bin` is not in your `PATH` yet. Add it once:

- **Zsh (default on modern macOS):**
  ```sh
  echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.zshrc
  source ~/.zshrc
  ```
- **Bash:**
  ```sh
  echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.bash_profile
  source ~/.bash_profile
  ```
- **Fish:**
  ```fish
  fish_add_path ~/.local/bin
  ```

> **Tip:** To install into a different folder (for example `/usr/local/bin`) or pin a version, pass environment variables:
> ```sh
> curl -fsSL https://raw.githubusercontent.com/utsavshrestha-055/alfred-alias/main/install.sh | INSTALL_DIR=/usr/local/bin sh
> ```
> You can also set `VERSION=0.1.9` to install a specific release.

---

### Linux (x86_64 & ARM64)

Open your terminal and run:

```sh
curl -fsSL https://raw.githubusercontent.com/utsavshrestha-055/alfred-alias/main/install.sh | sh
```

This downloads the Linux binary for your CPU (`x86_64` or `aarch64`/`arm64`), verifies its SHA-256 checksum, and installs it to `~/.local/bin/alfred-alias`.

**If your terminal says `alfred-alias: command not found`:**
Add `~/.local/bin` to your `PATH` and reload your shell config:

- **Bash (most Linux distros):**
  ```sh
  echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.bashrc
  source ~/.bashrc
  ```
- **Zsh:**
  ```sh
  echo 'export PATH="$PATH:$HOME/.local/bin"' >> ~/.zshrc
  source ~/.zshrc
  ```
- **Fish:**
  ```fish
  fish_add_path ~/.local/bin
  ```

---

### Windows (PowerShell)

Open **PowerShell** (or **Windows Terminal**) and run:

```powershell
irm https://raw.githubusercontent.com/utsavshrestha-055/alfred-alias/main/install.ps1 | iex
```

This downloads `alfred-alias.exe`, verifies its SHA-256 checksum, installs it to `%LOCALAPPDATA%\alfred-alias\bin\alfred-alias.exe`, and adds that folder to your user `Path`.

**Important:** Close PowerShell and open a **new** PowerShell window so Windows picks up the updated `Path`.

> **If PowerShell blocks running scripts**, run this once to allow local/signed scripts for your Windows user:
> ```powershell
> Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
> ```

---

### Manual download or build from source

**Manual binary download (all systems):**
1. Open the [Releases](https://github.com/utsavshrestha-055/alfred-alias/releases) page.
2. Download the file for your system (`linux-gnu`, `apple-darwin`, or `windows-msvc.exe`) and `SHA256SUMS`.
3. Verify the checksum against `SHA256SUMS`:
   - **Linux:** `sha256sum <downloaded-file>` (or `sha256sum -c SHA256SUMS --ignore-missing`)
   - **macOS:** `shasum -a 256 <downloaded-file>` and compare the hash to its line in `SHA256SUMS`
   - **Windows (PowerShell):** `(Get-FileHash .\alfred-alias-*.exe -Algorithm SHA256).Hash` and compare it to `SHA256SUMS`.
4. Rename the binary to `alfred-alias` (`alfred-alias.exe` on Windows), make it executable on macOS/Linux (`chmod +x alfred-alias`), and move it into a folder on your `PATH`.

**Build from source (for unsupported CPUs/OSes or local development):**

```sh
git clone https://github.com/utsavshrestha-055/alfred-alias.git
cd alfred-alias
cargo build --release
```

The compiled binary is created at `target/release/alfred-alias` (or `target\release\alfred-alias.exe` on Windows).

---

## Step 2: Set up your shell (one-time)

Run this command once to connect `alfred-alias` to your terminal:

```sh
alfred-alias setup
```

`alfred-alias` automatically detects your shell (`zsh`, `bash`, or `fish` on macOS/Linux, and `powershell` on Windows).

If you use a specific shell—or want to set up multiple shells on the same machine—pass the shell name directly:

| Shell | Command | File updated | Line added |
| --- | --- | --- | --- |
| **Zsh** | `alfred-alias setup zsh` | `~/.zshrc` | `eval "$(alfred-alias init zsh)"` |
| **Bash** | `alfred-alias setup bash` | `~/.bashrc` | `eval "$(alfred-alias init bash)"` |
| **Fish** | `alfred-alias setup fish` | `~/.config/fish/config.fish` | `alfred-alias init fish \| source` |
| **PowerShell (Windows 5.1 & 7+)** | `alfred-alias setup powershell` | Both `Documents\PowerShell\Microsoft.PowerShell_profile.ps1` (PS 7+) and `Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1` (PS 5.1) | `alfred-alias init powershell \| Out-String \| Invoke-Expression` |
| **PowerShell (macOS/Linux)** | `alfred-alias setup powershell` | `~/.config/powershell/Microsoft.PowerShell_profile.ps1` | `alfred-alias init powershell \| Out-String \| Invoke-Expression` |

### Activate it

Close your terminal and **open a new terminal window** (or reload your profile right away):

- **Zsh:** `source ~/.zshrc`
- **Bash:** `source ~/.bashrc`
- **Fish:** `source ~/.config/fish/config.fish`
- **PowerShell:** `. $PROFILE`

### Notes for macOS Bash & Windows PowerShell

- **Bash on macOS:** macOS Terminal opens Bash as a login shell, which reads `~/.bash_profile` instead of `~/.bashrc`. If your aliases don't load in macOS Bash, run:
  ```sh
  echo 'if [ -f ~/.bashrc ]; then source ~/.bashrc; fi' >> ~/.bash_profile
  ```
- **PowerShell (Windows):**
  - Windows has **two** separate PowerShell versions with separate profile files:
    - **Windows PowerShell 5.1** (built into Windows): `Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1`
    - **PowerShell 7+** (`pwsh`): `Documents\PowerShell\Microsoft.PowerShell_profile.ps1`
  - `alfred-alias setup` configures **both** profiles automatically so your aliases work no matter which PowerShell window or editor terminal you open.
  - If opening a new PowerShell window shows a script execution error, check `Get-ExecutionPolicy -List` and run `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.
  - PowerShell aliases are created as functions so arguments pass through cleanly. Unlike bash/zsh/fish, PowerShell does not auto-reload aliases mid-session—after adding, editing, or removing an alias, run `. $PROFILE` or open a new PowerShell window.

---

## Quick start & everyday use

### Interactive menu (easiest)

Run `alfred-alias` with no arguments to open an arrow-key menu to list, add, edit, delete, or theme your aliases:

```sh
alfred-alias
```

### Direct commands

```sh
alfred-alias add ll as ls -alF      # Create an alias ("as" is optional)
alfred-alias list                   # Show all aliases (short: ls)
alfred-alias edit ll as ls -lah     # Change an existing alias
alfred-alias remove ll              # Delete an alias (short: rm)
```

> **Allowed alias names:** letters, numbers, `_`, `-`, and `.`

### All commands

| Command | What it does |
| --- | --- |
| `alfred-alias` | Open the interactive menu |
| `alfred-alias add NAME [as] COMMAND...` | Create a new alias |
| `alfred-alias list` (or `ls`) | List all saved aliases |
| `alfred-alias edit NAME [as] COMMAND...` | Update an existing alias |
| `alfred-alias remove NAME` (or `rm NAME`) | Delete an alias |
| `alfred-alias setup [SHELL]` | Add startup line to your shell (`bash`, `zsh`, `fish`, `powershell`) |
| `alfred-alias theme [COLOR]` | Pick or set an accent color (`batman`, `cyan`, `green`, `magenta`, `blue`, `red`, `white`) |
| `alfred-alias update [--check] [--yes] [--version X.Y.Z]` | Check for or install updates |

In **bash**, **zsh**, and **fish**, aliases reload automatically right after every `add`, `edit`, or `remove`.

---

## Updating

To check for a newer release without installing:

```sh
alfred-alias update --check
```

To install the latest release (with SHA-256 verification):

```sh
alfred-alias update
```

Use `--yes` to skip the confirmation prompt, or `--version 0.1.11` to install a specific version. If you installed via a package manager, `alfred-alias update` prints the upgrade command for that package manager.

Normal interactive commands also check for updates at most once every 24 hours (never during shell startup `init`, in CI, or when output is piped). To disable update checks:
- **For one command:** `ALFRED_ALIAS_NO_UPDATE_CHECK=1 alfred-alias list`
- **Permanently:** set `"disabled": true` inside `update.json` in your config folder.

---

## Where your files are stored

| Platform | Config folder |
| --- | --- |
| **macOS** | `~/Library/Application Support/alfred-alias/` |
| **Linux** | `~/.config/alfred-alias/` (or `$XDG_CONFIG_HOME/alfred-alias/`) |
| **Windows** | `%APPDATA%\alfred-alias\` (usually `C:\Users\<YourName>\AppData\Roaming\alfred-alias\`) |

Inside that folder, you may see:
- `aliases.json` — your saved aliases
- `theme.json` — your chosen accent color
- `update.json` — update check cache and opt-out setting

---

## Uninstall (all systems)

To cleanly remove `alfred-alias` without leaving broken startup commands behind, follow these 3 steps for your system.

### 1. Remove the shell startup line first

Open your shell's config file and delete the `# added by alfred-alias` comment and the line right below it:

- **macOS / Linux — Zsh:** open `~/.zshrc` and remove:
  ```sh
  # added by alfred-alias
  eval "$(alfred-alias init zsh)"
  ```
- **macOS / Linux — Bash:** open `~/.bashrc` (and `~/.bash_profile` if you added it there) and remove:
  ```sh
  # added by alfred-alias
  eval "$(alfred-alias init bash)"
  ```
- **macOS / Linux — Fish:** open `~/.config/fish/config.fish` and remove:
  ```fish
  # added by alfred-alias
  alfred-alias init fish | source
  ```
- **Windows — PowerShell:** open whichever profile(s) you use (`notepad $PROFILE` inside PowerShell, or check both `Documents\PowerShell\Microsoft.PowerShell_profile.ps1` for PS 7+ and `Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1` for PS 5.1) and remove:
  ```powershell
  # added by alfred-alias
  alfred-alias init powershell | Out-String | Invoke-Expression
  ```
- **macOS / Linux — PowerShell:** open `~/.config/powershell/Microsoft.PowerShell_profile.ps1` and remove the same two lines.

*(If you added `export PATH="$PATH:$HOME/.local/bin"` solely for `alfred-alias`, you can remove that line too.)*

### 2. Delete the `alfred-alias` program

- **macOS / Linux (if installed via `install.sh`):**
  ```sh
  rm -f ~/.local/bin/alfred-alias
  ```
  *(If you used a custom `INSTALL_DIR`, remove `$INSTALL_DIR/alfred-alias` instead.)*

- **Windows (if installed via `install.ps1`):**
  Run in PowerShell:
  ```powershell
  Remove-Item -Recurse -Force "$env:LOCALAPPDATA\alfred-alias"
  ```
  *(Optional)* To also clean your user `Path`: press **Win**, search **"Edit environment variables for your account"**, edit `Path`, and delete the `...\alfred-alias\bin` entry.

### 3. Delete your saved aliases and settings (optional)

Skip this step if you might reinstall later and want to keep your aliases.

- **macOS:**
  ```sh
  rm -rf "$HOME/Library/Application Support/alfred-alias"
  ```
- **Linux:**
  ```sh
  rm -rf "${XDG_CONFIG_HOME:-$HOME/.config}/alfred-alias"
  ```
- **Windows (PowerShell):**
  ```powershell
  Remove-Item -Recurse -Force "$env:APPDATA\alfred-alias"
  ```

Finally, **close and reopen your terminal** so any aliases loaded in the current window are cleared.

---

## Verify & debug profile loading

If you added an alias (for example `pa`) and your terminal says `command not found` or `is not recognized as the name of a cmdlet`, walk through these checks for your OS to see exactly where loading stopped.

### 1. Quick sanity check (all systems)

Confirm `alfred-alias` itself works, your alias is saved, and it can generate shell code:

```sh
alfred-alias --version
alfred-alias list
```

If `alfred-alias --version` fails, `alfred-alias` is not on your `PATH` yet (see [Step 1: Install](#step-1-install)). If your alias isn't in `alfred-alias list`, add it first with `alfred-alias add ...`.

### 2. Windows (PowerShell 5.1 & PowerShell 7+)

The most common Windows issue is editing or checking the wrong PowerShell profile, or PowerShell's execution policy blocking profile scripts.

1. **Check which PowerShell version and exact `$PROFILE` path your current window uses:**
   ```powershell
   $PSVersionTable.PSVersion
   $PROFILE
   ```
   - Version `5.1.x` loads `...\Documents\WindowsPowerShell\Microsoft.PowerShell_profile.ps1`.
   - Version `7.x` loads `...\Documents\PowerShell\Microsoft.PowerShell_profile.ps1`.
   - *(Note: If you use OneDrive folder backup, `Documents` may live under `OneDrive\Documents`—`$PROFILE` always points to the right one.)*

2. **Check whether the active `$PROFILE` exists and contains `alfred-alias`:**
   ```powershell
   Test-Path $PROFILE
   Get-Content $PROFILE
   ```
   You should see:
   ```powershell
   # added by alfred-alias
   alfred-alias init powershell | Out-String | Invoke-Expression
   ```
   - If `Test-Path $PROFILE` is `False` or those lines are missing, run `alfred-alias setup powershell` (or add them directly to `$PROFILE`), then reload:
     ```powershell
     . $PROFILE
     ```

3. **Check if Windows PowerShell is blocking profile scripts from running:**
   ```powershell
   Get-ExecutionPolicy -List
   ```
   If `CurrentUser` (and `LocalMachine`) is `Restricted` or `Undefined`, PowerShell skips or blocks `$PROFILE` on startup. Allow local scripts for your user once, then reload:
   ```powershell
   Set-ExecutionPolicy -Scope CurrentUser RemoteSigned
   . $PROFILE
   ```

4. **Confirm your alias is actually loaded in the current session:**
   ```powershell
   alfred-alias init powershell
   Get-Command <your-alias-name>
   ```
   `Get-Command <your-alias-name>` should show `CommandType: Function`. Remember to run `. $PROFILE` (or open a new window) whenever you add or edit aliases in PowerShell.

### 3. macOS & Linux (Zsh, Bash, Fish)

1. **Check which shell you are actually running:**
   ```sh
   echo "$SHELL"
   ps -p $$
   ```

2. **Check that your startup file contains the `alfred-alias` line:**
   - **Zsh:** `grep -n alfred-alias ~/.zshrc`
   - **Bash (Linux):** `grep -n alfred-alias ~/.bashrc`
   - **Bash (macOS):** `grep -n alfred-alias ~/.bashrc ~/.bash_profile` *(macOS Terminal starts login shells, which read `~/.bash_profile` instead of `~/.bashrc`; add `if [ -f ~/.bashrc ]; then source ~/.bashrc; fi` to `~/.bash_profile` if needed)*
   - **Fish:** `grep -n alfred-alias ~/.config/fish/config.fish`

   If nothing matches, run `alfred-alias setup` (or `alfred-alias setup <zsh|bash|fish>`).

3. **Reload your profile manually to catch any errors:**
   - **Zsh:** `source ~/.zshrc`
   - **Bash:** `source ~/.bashrc` *(or `source ~/.bash_profile` on macOS)*
   - **Fish:** `source ~/.config/fish/config.fish`

4. **Confirm the alias is active in memory:**
   - **Zsh / Bash:** `type <your-alias-name>`
   - **Fish:** `functions <your-alias-name>`

---

## Troubleshooting

- **`alfred-alias: command not found` after installing:**
  Make sure the install directory (`~/.local/bin` on macOS/Linux, or `%LOCALAPPDATA%\alfred-alias\bin` on Windows) is in your `PATH`, then open a **new** terminal window.
- **My aliases don't work after running `alfred-alias add ...`:**
  1. Make sure you ran `alfred-alias setup` at least once.
  2. Open a new terminal window (or run `. $PROFILE` in PowerShell).
  3. On macOS using Bash, ensure `~/.bash_profile` sources `~/.bashrc`.
- **PowerShell says running scripts is disabled:**
  Run `Get-ExecutionPolicy -List` to inspect your policy, then run `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned`.
- **Update fails:**
  Check your internet connection, write permissions on the directory containing the `alfred-alias` binary, and that a release exists for your platform on [Releases](https://github.com/utsavshrestha-055/alfred-alias/releases).

---

## Contributing & License

See [CONTRIBUTING.md](CONTRIBUTING.md) for development and release instructions. Bug reports and feature ideas are welcome through GitHub Issues.

MIT License. See [LICENSE](LICENSE).
