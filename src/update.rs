use anyhow::{Context, Result, bail};
use semver::Version;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{IsTerminal, Read, Write},
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use crate::theme;

const REPO: &str = "utsavshrestha-055/alfred-alias";
const LATEST_WEB: &str = "https://github.com/utsavshrestha-055/alfred-alias/releases/latest";
const API: &str = "https://api.github.com/repos/utsavshrestha-055/alfred-alias/releases/latest";
const DAY: u64 = 24 * 60 * 60;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    html_url: String,
    body: Option<String>,
}
#[derive(Serialize, Deserialize, Default)]
struct Cache {
    last_check: u64,
    latest_version: Option<String>,
    disabled: bool,
}

fn cache_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("alfred-alias").join("update.json"))
}
fn read_cache() -> Cache {
    cache_path()
        .and_then(|p| fs::read(p).ok())
        .and_then(|b| serde_json::from_slice(&b).ok())
        .unwrap_or_default()
}
fn write_cache(c: &Cache) {
    if let Some(p) = cache_path() {
        if let Some(d) = p.parent() {
            let _ = fs::create_dir_all(d);
        }
        if let Ok(b) = serde_json::to_vec(c) {
            let _ = fs::write(p, b);
        }
    }
}
fn should_check(now: u64, last: u64) -> bool {
    now.saturating_sub(last) >= DAY
}

pub fn version_is_newer(current: &str, candidate: &str) -> bool {
    match (
        Version::parse(current),
        Version::parse(candidate.trim_start_matches('v')),
    ) {
        (Ok(a), Ok(b)) => b > a,
        _ => false,
    }
}
fn parse_tag_from_location(location: &str) -> Option<String> {
    let (_, after) = location.split_once("/tag/")?;
    let tag = after.split(['?', '#', '/']).next()?.trim();
    (!tag.is_empty()).then(|| tag.to_string())
}

fn latest() -> Result<Release> {
    if let Ok(resp) = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .redirects(0)
        .build()
        .get(LATEST_WEB)
        .set("User-Agent", "alfred-alias")
        .call()
    {
        if let Some(tag) = resp.header("location").and_then(parse_tag_from_location) {
            return Ok(Release {
                html_url: format!("https://github.com/{REPO}/releases/tag/{tag}"),
                tag_name: tag,
                body: None,
            });
        }
    }

    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .build()
        .get(API)
        .set("User-Agent", "alfred-alias")
        .call()
        .context("could not contact GitHub (check your internet connection or rate limit)")?
        .into_json()
        .context("GitHub returned an invalid release response")
}

fn release_for(version: &str) -> Result<Release> {
    let clean = version.trim_start_matches('v');
    let tag = format!("v{clean}");
    let html_url = format!("https://github.com/{REPO}/releases/tag/{tag}");
    // Verify the tag page exists on github.com without consuming REST API quota.
    ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build()
        .head(&html_url)
        .set("User-Agent", "alfred-alias")
        .call()
        .context("could not find that GitHub release")?;

    // Best-effort fetch of release notes from the API (ignored if rate-limited).
    let body = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(4))
        .build()
        .get(&format!(
            "https://api.github.com/repos/{REPO}/releases/tags/{tag}"
        ))
        .set("User-Agent", "alfred-alias")
        .call()
        .ok()
        .and_then(|r| r.into_json::<Release>().ok())
        .and_then(|r| r.body);

    Ok(Release {
        tag_name: tag,
        html_url,
        body,
    })
}

pub fn maybe_notify() {
    if !std::io::stdout().is_terminal()
        || std::env::var_os("CI").is_some()
        || std::env::var("ALFRED_ALIAS_NO_UPDATE_CHECK")
            .ok()
            .as_deref()
            == Some("1")
    {
        return;
    }
    let mut c = read_cache();
    if c.disabled {
        return;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if !should_check(now, c.last_check) {
        return;
    }
    c.last_check = now;
    if let Ok(r) = latest() {
        let v = r.tag_name.trim_start_matches('v').to_string();
        c.latest_version = Some(v.clone());
        write_cache(&c);
        if version_is_newer(env!("CARGO_PKG_VERSION"), &v) {
            eprintln!(
                "{} A new version of alfred-alias is available: {} -> {}. Run `alfred-alias update` to upgrade.",
                theme::accent("Update available:"),
                env!("CARGO_PKG_VERSION"),
                v
            );
        }
    } else {
        write_cache(&c);
    }
}

pub fn run(check: bool, yes: bool, requested: Option<&str>) -> Result<()> {
    let current = Version::parse(env!("CARGO_PKG_VERSION"))?;
    println!(
        "{} Checking GitHub for release information...",
        theme::accent("[1/4]")
    );
    let release = match requested {
        Some(v) => release_for(v.trim_start_matches('v'))?,
        None => latest()?,
    };
    let target = requested
        .map(|v| v.trim_start_matches('v'))
        .unwrap_or_else(|| release.tag_name.trim_start_matches('v'));
    let target_version =
        Version::parse(target).context("version must be valid SemVer, such as 1.2.3")?;
    if requested.is_none() && target_version <= current {
        println!(
            "  {} You already have the latest version ({current}).",
            theme::success_label()
        );
        return Ok(());
    }
    if check {
        println!(
            "  {} Current: {current} → latest release: {target_version} ({})",
            theme::success_label(),
            release.html_url
        );
        return Ok(());
    }
    if let Some(cmd) = manager_command() {
        println!(
            "This installation is package-managed. Upgrade with: {}",
            theme::accent(cmd)
        );
        return Ok(());
    }
    let (triple, suffix) = target_triple();
    if triple == "unsupported" {
        bail!("this operating system or CPU architecture is not supported by the release updater");
    }
    println!(
        "  {} Release v{target_version} (current: v{current}, target: {triple})",
        theme::success_label()
    );
    if !yes {
        let prompt_theme = theme::interactive();
        if !dialoguer::Confirm::with_theme(&prompt_theme)
            .with_prompt(format!("Install alfred-alias {target_version}?"))
            .default(false)
            .interact()?
        {
            return Ok(());
        }
    }
    let exe = std::env::current_exe().context("could not locate this executable")?;
    let name = format!("alfred-alias-v{target_version}-{triple}{suffix}");
    let base = format!("https://github.com/{REPO}/releases/download/v{target_version}");
    let asset_url = format!("{base}/{name}");
    println!("{} Downloading {name}...", theme::accent("[2/4]"));
    println!("  {}", theme::muted(&asset_url));
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(60))
        .build();
    let response = agent
        .get(&asset_url)
        .set("User-Agent", "alfred-alias")
        .call()
        .context("download failed; verify that this release has an asset for your platform")?;
    let bytes = download_with_progress(response)?;
    println!(
        "  {} Downloaded {name} ({})",
        theme::success_label(),
        format_bytes(bytes.len() as u64)
    );

    println!(
        "{} Downloading SHA256SUMS and verifying checksum...",
        theme::accent("[3/4]")
    );
    let sums = agent
        .get(&format!("{base}/SHA256SUMS"))
        .set("User-Agent", "alfred-alias")
        .call()
        .context("could not download SHA256SUMS")?
        .into_string()?;
    let expected = sums
        .lines()
        .find_map(|line| {
            let mut p = line.split_whitespace();
            let hash = p.next()?;
            let file = p.next()?.trim_start_matches('*');
            (file == name).then(|| hash.to_ascii_lowercase())
        })
        .context("asset is missing from SHA256SUMS")?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if expected != actual {
        bail!("checksum verification failed for {name}");
    }
    println!(
        "  {} Checksum verified (SHA-256: {}…)",
        theme::success_label(),
        &actual[..12]
    );

    println!(
        "{} Installing update to {}...",
        theme::accent("[4/4]"),
        exe.display()
    );
    install(&exe, &bytes)?;
    #[cfg(not(windows))]
    println!("  {} Updated to v{target_version}.", theme::success_label());
    println!(
        "  Release notes: {}",
        theme::muted(release_url(&target_version))
    );
    if let Some(body) = release.body {
        if !body.is_empty() {
            println!("\n{body}");
        }
    }
    Ok(())
}

fn download_with_progress(response: ureq::Response) -> Result<Vec<u8>> {
    let total = response
        .header("Content-Length")
        .and_then(|v| v.parse::<u64>().ok());
    let mut reader = response.into_reader();
    let mut bytes = Vec::with_capacity(total.unwrap_or(0) as usize);
    let mut chunk = [0_u8; 16 * 1024];
    let is_tty = std::io::stdout().is_terminal();
    let mut last_draw = Instant::now();

    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        bytes.extend_from_slice(&chunk[..n]);
        if is_tty && last_draw.elapsed() >= Duration::from_millis(60) {
            draw_progress(bytes.len() as u64, total);
            last_draw = Instant::now();
        }
    }

    if is_tty && !bytes.is_empty() {
        draw_progress(bytes.len() as u64, total);
        print!("\r\x1b[2K");
        let _ = std::io::stdout().flush();
    }
    Ok(bytes)
}

fn draw_progress(downloaded: u64, total: Option<u64>) {
    print!("\r\x1b[2K  {}", render_progress_line(downloaded, total));
    let _ = std::io::stdout().flush();
}

fn render_progress_line(downloaded: u64, total: Option<u64>) -> String {
    match total {
        Some(total) if total > 0 => {
            let pct = ((downloaded as f64 / total as f64) * 100.0).min(100.0);
            let width = 24;
            let filled = ((pct / 100.0) * width as f64).round() as usize;
            let bar = format!(
                "{}{}",
                "█".repeat(filled.min(width)),
                "░".repeat(width.saturating_sub(filled))
            );
            format!(
                "[{bar}] {:>3.0}% ({} / {})",
                pct,
                format_bytes(downloaded),
                format_bytes(total)
            )
        }
        _ => format!("Downloading… {}", format_bytes(downloaded)),
    }
}

fn format_bytes(bytes: u64) -> String {
    const MB: f64 = 1024.0 * 1024.0;
    const KB: f64 = 1024.0;
    if bytes >= 1024 * 1024 {
        format!("{:.2} MB", bytes as f64 / MB)
    } else if bytes >= 1024 {
        format!("{:.1} KB", bytes as f64 / KB)
    } else {
        format!("{bytes} B")
    }
}

fn release_url(v: &Version) -> String {
    format!("https://github.com/{REPO}/releases/tag/v{v}")
}
fn target_triple() -> (&'static str, &'static str) {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("linux", "x86_64") => ("x86_64-unknown-linux-gnu", ""),
        ("linux", "aarch64") => ("aarch64-unknown-linux-gnu", ""),
        ("macos", "x86_64") => ("x86_64-apple-darwin", ""),
        ("macos", "aarch64") => ("aarch64-apple-darwin", ""),
        ("windows", "x86_64") => ("x86_64-pc-windows-msvc", ".exe"),
        _ => ("unsupported", ""),
    }
}
fn manager_command() -> Option<&'static str> {
    let p = std::env::current_exe()
        .ok()?
        .to_string_lossy()
        .to_ascii_lowercase();
    if p.contains("/cellar/") || p.contains("/homebrew/") {
        Some("brew upgrade alfred-alias")
    } else if p.contains("\\scoop\\") {
        Some("scoop update alfred-alias")
    } else if p.contains("/.cargo/bin/") || p.contains("\\.cargo\\bin\\") {
        Some("cargo install alfred-alias --force")
    } else {
        None
    }
}
fn install(exe: &Path, bytes: &[u8]) -> Result<()> {
    let parent = exe.parent().context("executable has no parent directory")?;
    let temp = parent.join(format!(
        "alfred-alias.new{}",
        if cfg!(windows) { ".exe" } else { "" }
    ));
    let backup = parent.join(format!(
        "alfred-alias.backup{}",
        if cfg!(windows) { ".exe" } else { "" }
    ));
    fs::write(&temp, bytes)
        .with_context(|| format!("cannot write update to {}", parent.display()))?;
    #[cfg(windows)]
    {
        // Windows locks the running executable; let a local helper swap it
        // after this process exits.
        let helper = parent.join("alfred-alias-update.ps1");
        let log = parent.join("alfred-alias-update.log");
        fs::write(
            &helper,
            r#"param($Exe, $New, $Backup, $ParentPid, $Log, $Script)
try {
  Wait-Process -Id $ParentPid -ErrorAction SilentlyContinue
  if (Test-Path $Backup) { Remove-Item $Backup -Force }
  Move-Item $Exe $Backup -Force
  try {
    Move-Item $New $Exe -Force
    & $Exe --version | Out-Null
    if ($LASTEXITCODE -ne 0) { throw 'new executable failed its version check' }
    Remove-Item $Backup -Force
    Set-Content -Path $Log -Value 'Update installed successfully.'
  } catch {
    if (Test-Path $Exe) { Remove-Item $Exe -Force }
    Move-Item $Backup $Exe -Force
    Set-Content -Path $Log -Value "Update failed; previous binary restored: $_"
  }
} catch { Set-Content -Path $Log -Value "Update failed: $_" }
finally { Remove-Item $Script -Force -ErrorAction SilentlyContinue }
"#,
        )?;
        let powershell =
            if Path::new(r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe").exists() {
                r"C:\Windows\System32\WindowsPowerShell\v1.0\powershell.exe"
            } else {
                "pwsh"
            };
        Command::new(powershell)
            .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
            .arg(&helper)
            .arg(exe)
            .arg(&temp)
            .arg(&backup)
            .arg(std::process::id().to_string())
            .arg(&log)
            .arg(&helper)
            .spawn()
            .context("could not start the Windows update helper")?;
        println!(
            "  {} Update helper started. Windows will replace alfred-alias.exe as soon as this command exits.",
            theme::success_label()
        );
        println!(
            "  {}",
            theme::muted(format!("Helper log: {}", log.display()))
        );
        Ok(())
    }
    #[cfg(not(windows))]
    {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&temp, fs::Permissions::from_mode(0o755))?;
        }
        if backup.exists() {
            fs::remove_file(&backup)?;
        }
        fs::rename(exe, &backup)
            .context("cannot move old executable; check directory permissions")?;
        if let Err(e) = fs::rename(&temp, exe) {
            let _ = fs::rename(&backup, exe);
            return Err(e).context("could not install update; previous binary restored");
        }
        let good = Command::new(exe)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false);
        if !good {
            let _ = fs::remove_file(exe);
            let _ = fs::rename(&backup, exe);
            bail!("updated binary failed its version check; previous binary restored");
        }
        let _ = fs::remove_file(backup);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn semver_comparison_is_numeric_and_prerelease_aware() {
        assert!(version_is_newer("0.9.0", "0.10.0"));
        assert!(!version_is_newer("1.0.0", "1.0.0-rc.1"));
        assert!(!version_is_newer("bad", "1.0.0"));
    }
    #[test]
    fn cache_is_fresh_until_24_hours() {
        assert!(!should_check(10 + DAY - 1, 10));
        assert!(should_check(10 + DAY, 10));
        assert!(!should_check(5, 10));
    }
    #[test]
    fn formats_byte_sizes_and_progress_bar() {
        assert_eq!(format_bytes(512), "512 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(3 * 1024 * 1024), "3.00 MB");
        let line = render_progress_line(512 * 1024, Some(1024 * 1024));
        assert!(line.contains("50%"));
        assert!(line.contains("512.0 KB / 1.00 MB"));
    }
    #[test]
    fn extracts_tag_from_github_redirect_location() {
        assert_eq!(
            parse_tag_from_location(
                "https://github.com/utsavshrestha-055/alfred-alias/releases/tag/v0.1.11"
            ),
            Some("v0.1.11".to_string())
        );
        assert_eq!(
            parse_tag_from_location("/utsavshrestha-055/alfred-alias/releases/tag/v1.2.3?foo=1"),
            Some("v1.2.3".to_string())
        );
        assert_eq!(parse_tag_from_location("https://github.com/"), None);
    }
}
