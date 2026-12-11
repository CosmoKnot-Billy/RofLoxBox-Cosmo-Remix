//! Looking for a newer release on GitHub, in the background. Cosmo Remix
//! releases are tagged v0.1, v0.2, … (packaging/cosmo-remix/VERSION).
//!
//! On a Mac a click installs the release: download, check, swap the .app,
//! and open it again once this one has quit. Elsewhere (and when that can't
//! be done) the release page opens instead.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};

/// Where releases are published.
const LATEST: &str = "https://api.github.com/repos/CosmoKnot-Billy/RofLoxBox-Cosmo-Remix/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/CosmoKnot-Billy/RofLoxBox-Cosmo-Remix/releases/latest";

#[derive(Debug, Clone, PartialEq)]
pub struct Release {
    /// "0.36.0"
    pub version: String,
    /// The release's page.
    pub url: String,
    /// The Mac download, if this release has one with its checksums.
    mac: Option<MacDownload>,
}

#[derive(Debug, Clone, PartialEq)]
struct MacDownload {
    name: String,
    zip: String,
    sums: String,
}

/// What the last check found.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Newer(Release),
    UpToDate(String),
    Failed(String),
}

#[derive(Default)]
pub struct UpdateCheck {
    running: Option<Receiver<Result<Release, String>>>,
    pub outcome: Option<Outcome>,
    /// The newer release the top bar offers (until the user dismisses it).
    pub offer: Option<Release>,
    installing: Option<Receiver<Result<PathBuf, String>>>,
    /// The .app to open again at quit, once the new one is in its place.
    installed: Option<PathBuf>,
    /// Installing didn't work: offer the release page instead.
    install_failed: bool,
}

impl UpdateCheck {
    /// Starts a check unless one is running.
    pub fn start(&mut self) {
        if self.running.is_some() {
            return;
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let _ = tx.send(fetch_latest());
        });
        self.running = Some(rx);
    }

    pub fn checking(&self) -> bool {
        self.running.is_some()
    }

    /// Whether a click can install this release itself.
    pub fn can_install(&self, release: &Release) -> bool {
        !self.install_failed && release.mac.is_some() && running_app().is_some()
    }

    pub fn install(&mut self, release: &Release) {
        let (Some(download), Some(app)) = (release.mac.clone(), running_app()) else { return };
        if self.installing.is_some() {
            return;
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let result = install(&download, &app);
            if result.is_err() {
                let _ = std::fs::remove_dir_all(staging(&app));
            }
            let _ = tx.send(result.map(|()| app));
        });
        self.installing = Some(rx);
    }

    pub fn installing(&self) -> bool {
        self.installing.is_some()
    }

    pub fn installed(&self) -> bool {
        self.installed.is_some()
    }

    /// Whether the install worked, once it finishes (once).
    pub fn poll_install(&mut self) -> Option<Result<(), String>> {
        let result = self.installing.as_ref()?.try_recv().ok()?;
        self.installing = None;
        Some(match result {
            Ok(app) => {
                self.installed = Some(app);
                Ok(())
            }
            Err(err) => {
                self.install_failed = true;
                Err(err)
            }
        })
    }

    /// Called as the app quits: after an install, waits (in a shell) until
    /// this process is gone, removes the old app and opens the new one.
    pub fn relaunch(&self) {
        let Some(app) = &self.installed else { return };
        let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; rm -rf "$1"; open "$2""#;
        let _ = Command::new("/bin/sh")
            .args(["-c", script, &std::process::id().to_string()])
            .arg(staging(app))
            .arg(app)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }

    /// The outcome once a check finishes (once).
    pub fn poll(&mut self, current: &str) -> Option<&Outcome> {
        let result = self.running.as_ref()?.try_recv().ok()?;
        self.running = None;
        let outcome = match result {
            Ok(release) if is_newer(&release.version, current) => {
                self.offer = Some(release.clone());
                Outcome::Newer(release)
            }
            Ok(release) => Outcome::UpToDate(release.version),
            Err(err) => Outcome::Failed(err),
        };
        self.outcome = Some(outcome);
        self.outcome.as_ref()
    }
}

/// The latest release, asked of GitHub with curl (macOS, Windows 10 and
/// later, and Linux have it). Only the app's name goes along.
fn fetch_latest() -> Result<Release, String> {
    let output = crate::stems::no_window(&mut std::process::Command::new("curl"))
        .args(["-fsSL", "--max-time", "10", "-A", crate::APP_NAME])
        .args(["-H", "Accept: application/vnd.github+json", LATEST])
        .stdin(std::process::Stdio::null())
        .output()
        .map_err(|e| format!("needs curl: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let json: serde_json::Value =
        serde_json::from_slice(&output.stdout).map_err(|e| format!("unreadable answer: {e}"))?;
    let tag = json["tag_name"].as_str().ok_or("no release found")?;
    let url = json["html_url"].as_str().unwrap_or(RELEASES_PAGE);
    Ok(Release {
        version: tag.trim_start_matches('v').to_owned(),
        url: url.to_owned(),
        mac: mac_download(&json),
    })
}

fn mac_download(json: &serde_json::Value) -> Option<MacDownload> {
    let find = |end: &str| {
        json["assets"].as_array()?.iter().find_map(|a| {
            let name = a["name"].as_str().filter(|n| n.ends_with(end))?;
            Some((name.to_owned(), a["browser_download_url"].as_str()?.to_owned()))
        })
    };
    let (name, zip) = find("-macos.zip")?;
    let (_, sums) = find("SHA256SUMS.txt")?;
    Some(MacDownload { name, zip, sums })
}

/// The .app this is running from, if it can be replaced where it is (not
/// from the disk image, nor from macOS's read-only copy of a fresh
/// download).
fn running_app() -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let exe = std::env::current_exe().ok()?;
    let app = exe.ancestors().nth(3)?;
    let text = app.to_str()?;
    (text.ends_with(".app") && !text.starts_with("/Volumes/") && !text.contains("/AppTranslocation/"))
        .then(|| app.to_owned())
}

/// Beside the app, so that moving it into place is a rename on one disk.
fn staging(app: &Path) -> PathBuf {
    app.with_file_name(".cosmo-remix-update")
}

fn run(command: &mut Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let output = command.stdin(Stdio::null()).output().map_err(|e| format!("{name}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{name}: {}", String::from_utf8_lossy(&output.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn download(url: &str, to: &Path) -> Result<(), String> {
    run(Command::new("curl")
        .args(["-fsSL", "--proto", "=https", "--max-time", "600", "-A", crate::APP_NAME, "-o"])
        .arg(to)
        .arg(url))
    .map(drop)
}

/// The checksum listed for `name` in `shasum`'s "<hash>  <name>" lines.
fn listed_sum<'a>(sums: &'a str, name: &str) -> Option<&'a str> {
    sums.lines().find_map(|line| {
        let (sum, file) = line.split_once(char::is_whitespace)?;
        (file.trim_start().trim_start_matches('*') == name).then_some(sum)
    })
}

/// Downloads the release and puts it where `app` is. Until the last step
/// the installed app is untouched.
fn install(release: &MacDownload, app: &Path) -> Result<(), String> {
    let dir = staging(app);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).map_err(|e| format!("can't write next to the app: {e}"))?;
    let (zip, sums) = (dir.join("update.zip"), dir.join("sums.txt"));
    download(&release.zip, &zip)?;
    download(&release.sums, &sums)?;
    let sums = std::fs::read_to_string(&sums).map_err(|e| e.to_string())?;
    let hash = run(Command::new("shasum").args(["-a", "256"]).arg(&zip))?;
    if listed_sum(&sums, &release.name) != hash.split_whitespace().next() {
        return Err("the download doesn't match its checksum".to_owned());
    }
    run(Command::new("ditto").args(["-x", "-k"]).arg(&zip).arg(&dir))?;
    let new = std::fs::read_dir(&dir)
        .map_err(|e| e.to_string())?
        .filter_map(|entry| Some(entry.ok()?.path()))
        .find(|path| path.extension().is_some_and(|e| e == "app"))
        .ok_or("no app in the download")?;
    run(Command::new("codesign").args(["--verify", "--strict"]).arg(&new))?;
    let id = |app: &Path| {
        run(Command::new("plutil")
            .args(["-extract", "CFBundleIdentifier", "raw"])
            .arg(app.join("Contents/Info.plist")))
    };
    if id(&new)? != id(app)? {
        return Err("the download is a different app".to_owned());
    }
    swap(&new, app, &dir.join("old.app"))
}

/// `new` takes `app`'s place, `app` moves to `old`; on failure `app` stays.
fn swap(new: &Path, app: &Path, old: &Path) -> Result<(), String> {
    std::fs::rename(app, old).map_err(|e| format!("can't move the old app: {e}"))?;
    std::fs::rename(new, app).map_err(|e| {
        let _ = std::fs::rename(old, app);
        format!("can't put the new app in place: {e}")
    })
}

/// A version's parts, for comparing: 1.1, or 0.<n>.0-dev (what an
/// uncommitted build will become).
fn number(version: &str) -> Option<Vec<u64>> {
    version.trim_start_matches('v').split('-').next()?.split('.').map(|p| p.parse().ok()).collect()
}

/// Whether `latest` is newer than `current`.
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (number(latest), number(current)) {
        (Some(latest), Some(current)) => latest > current,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_by_commit_count() {
        assert!(is_newer("0.36.0", "0.35.0"));
        assert!(is_newer("v0.100.0", "0.99.0"));
        assert!(!is_newer("0.35.0", "0.35.0"));
        // A -dev build is the version it will become.
        assert!(!is_newer("0.36.0", "0.36.0-dev"));
        assert!(is_newer("0.37.0", "0.36.0-dev"));
        assert!(!is_newer("garbage", "0.1.0"));
        assert!(is_newer("v1.1", "1.0"));
        assert!(is_newer("2.0", "1.9"));
        assert!(!is_newer("v1.0", "1.0"));
    }

    #[test]
    fn finds_the_mac_download_and_its_checksum() {
        let asset = |n: &str| serde_json::json!({"name": n, "browser_download_url": format!("https://x/{n}")});
        let mut json = serde_json::json!({"assets": [asset("R-0.2-macos.dmg"), asset("R-0.2-macos.zip")]});
        // Without checksums there is nothing to install.
        assert_eq!(mac_download(&json), None);
        json["assets"].as_array_mut().unwrap().push(asset("SHA256SUMS.txt"));
        assert_eq!(mac_download(&json).unwrap().zip, "https://x/R-0.2-macos.zip");
        let sums = "aaa  R-0.2-macos.dmg\nbbb  R-0.2-macos.zip\n";
        assert_eq!(listed_sum(sums, "R-0.2-macos.zip"), Some("bbb"));
        assert_eq!(listed_sum(sums, "other.zip"), None);
    }

    #[test]
    fn a_failed_swap_keeps_the_app() {
        let dir = std::env::temp_dir().join(format!("cosmo-swap-{}", std::process::id()));
        let (app, new, old) = (dir.join("a.app"), dir.join("new.app"), dir.join("old.app"));
        std::fs::create_dir_all(&app).unwrap();
        assert!(swap(&new, &app, &old).is_err());
        assert!(app.is_dir() && !old.exists());
        std::fs::create_dir(&new).unwrap();
        swap(&new, &app, &old).unwrap();
        assert!(app.is_dir() && old.is_dir() && !new.exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
