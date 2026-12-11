//! Looking for a newer release on GitHub, in the background. Cosmo Remix
//! releases are tagged v0.1, v0.2, … (packaging/cosmo-remix/VERSION).
//!
//! On a Mac a click installs the release: download, check, swap the .app,
//! and open it again once this one has quit. On Windows it downloads and
//! checks the installer, and a helper runs it once this has quit (Windows
//! asks to allow it) and opens the app again. Elsewhere (and when that can't
//! be done) the release page opens instead.
//!
//! Every step goes in update-log.txt in the data folder; when one fails the
//! log is copied to the Desktop to send to Cosmo.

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
    /// The download for this system, if the release has one with its checksums.
    download: Option<Download>,
}

#[derive(Debug, Clone, PartialEq)]
struct Download {
    name: String,
    file: String,
    sums: String,
}

/// The app to open again, and on Windows the installer to run first.
type Ready = (PathBuf, Option<PathBuf>);

const PROBLEM_FILE: &str = "RB Cosmo Remix update problem.txt";

/// What the Windows helper does once the app has quit, as one PowerShell
/// command (a script file would meet the execution policy). Values come in
/// as environment variables; no double quotes in it. The app is opened
/// again whatever happened.
const WINDOWS_HELPER: &str = "
function Note($t) { Add-Content -Path $env:COSMO_LOG -Value ((Get-Date -Format 'yyyy-MM-dd HH:mm:ss') + '  ' + $t) };
$bad = $false;
Note 'helper: waiting for the app to quit';
Wait-Process -Id ([int]$env:COSMO_PID) -Timeout 120 -ErrorAction SilentlyContinue;
try {
  Note 'helper: running the installer';
  $p = Start-Process -FilePath $env:COSMO_SETUP -ArgumentList '/S' -Verb RunAs -Wait -PassThru -ErrorAction Stop;
  Note ('helper: installer exit code ' + $p.ExitCode);
  if ($p.ExitCode -ne 0) { $bad = $true }
} catch {
  Note ('helper: ' + $_.Exception.Message);
  if ($_.Exception.Message -notmatch 'cancel') { $bad = $true }
};
Note 'helper: opening the app';
try { Start-Process -FilePath $env:COSMO_EXE -ErrorAction Stop } catch { Note ('helper: ' + $_.Exception.Message); $bad = $true };
if ($bad) { Copy-Item -LiteralPath $env:COSMO_LOG -Destination (Join-Path ([Environment]::GetFolderPath('Desktop')) 'RB Cosmo Remix update problem.txt') -Force };
Remove-Item -LiteralPath $env:COSMO_SETUP -Force -ErrorAction SilentlyContinue
";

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
    installing: Option<Receiver<Result<Ready, String>>>,
    /// The app to open again at quit, once the update is ready: on a Mac the
    /// new one is already in its place.
    installed: Option<PathBuf>,
    /// On Windows: the installer to run at quit.
    setup: Option<PathBuf>,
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
        !self.install_failed && release.download.is_some() && running_app().is_some()
    }

    pub fn install(&mut self, release: &Release) {
        let (Some(download), Some(app)) = (release.download.clone(), running_app()) else { return };
        if self.installing.is_some() {
            return;
        }
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let result = install(&download, &app).map_err(|err| {
                let _ = std::fs::remove_dir_all(staging(&app));
                report_problem(err)
            });
            let _ = tx.send(result.map(|setup| (app, setup)));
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
            Ok((app, setup)) => {
                self.installed = Some(app);
                self.setup = setup;
                Ok(())
            }
            Err(err) => {
                self.install_failed = true;
                Err(err)
            }
        })
    }

    /// Called as the app quits: after an install, a helper waits until this
    /// process is gone. On a Mac it removes the old app and opens the new
    /// one; on Windows it runs the installer and opens the app.
    pub fn relaunch(&self) {
        let Some(app) = &self.installed else { return };
        let mut helper = match &self.setup {
            Some(setup) => {
                let mut helper = Command::new("powershell");
                helper
                    .args(["-NoProfile", "-NonInteractive", "-Command", &WINDOWS_HELPER.replace('\n', " ")])
                    .env("COSMO_PID", std::process::id().to_string())
                    .env("COSMO_SETUP", setup)
                    .env("COSMO_EXE", app)
                    .env("COSMO_LOG", log_path());
                helper
            }
            None => {
                let script = r#"while kill -0 "$0" 2>/dev/null; do sleep 0.2; done; rm -rf "$1"; open "$2""#;
                let mut helper = Command::new("/bin/sh");
                helper.args(["-c", script, &std::process::id().to_string()]).arg(staging(app)).arg(app);
                helper
            }
        };
        let _ = crate::stems::no_window(&mut helper)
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
        download: suffix().and_then(|end| find_download(&json, end)),
    })
}

/// The end of the download's name on this system, if it can be installed.
fn suffix() -> Option<&'static str> {
    if cfg!(target_os = "macos") {
        Some("-macos.zip")
    } else if cfg!(windows) {
        Some("-windows-x64-setup.exe")
    } else {
        None
    }
}

fn find_download(json: &serde_json::Value, end: &str) -> Option<Download> {
    let find = |end: &str| {
        json["assets"].as_array()?.iter().find_map(|a| {
            let name = a["name"].as_str().filter(|n| n.ends_with(end))?;
            Some((name.to_owned(), a["browser_download_url"].as_str()?.to_owned()))
        })
    };
    let (name, file) = find(end)?;
    let (_, sums) = find("SHA256SUMS.txt")?;
    Some(Download { name, file, sums })
}

/// What this is running from, if it can be updated where it is. Windows:
/// the program the installer put there (it wrote Uninstall.exe beside it).
/// Mac: the .app, not from the disk image nor from macOS's read-only copy
/// of a fresh download.
fn running_app() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    if cfg!(windows) {
        return exe.with_file_name("Uninstall.exe").is_file().then_some(exe);
    }
    if !cfg!(target_os = "macos") {
        return None;
    }
    let app = exe.ancestors().nth(3)?;
    let text = app.to_str()?;
    (text.ends_with(".app") && !text.starts_with("/Volumes/") && !text.contains("/AppTranslocation/"))
        .then(|| app.to_owned())
}

/// Windows: the temp folder. Mac: beside the app, so that moving it into
/// place is a rename on one disk.
fn staging(app: &Path) -> PathBuf {
    if cfg!(windows) {
        std::env::temp_dir().join("cosmo-remix-update")
    } else {
        app.with_file_name(".cosmo-remix-update")
    }
}

fn log_path() -> PathBuf {
    rofloxbox_library::data_dir().join("update-log.txt")
}

fn note(text: &str) {
    use std::io::Write;
    let line = format!("{}  {text}\n", chrono::Local::now().format("%Y-%m-%d %H:%M:%S"));
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log_path()) {
        let _ = file.write_all(line.as_bytes());
    }
}

fn desktop() -> Option<PathBuf> {
    let dir = if cfg!(windows) {
        // Asked of Windows: the Desktop may be kept in OneDrive.
        let found = run(Command::new("powershell").args(["-NoProfile", "-Command", "[Environment]::GetFolderPath('Desktop')"]));
        PathBuf::from(found.ok()?)
    } else {
        PathBuf::from(std::env::var_os("HOME")?).join("Desktop")
    };
    dir.is_dir().then_some(dir)
}

/// Notes the failure and puts the log on the Desktop; the message for the
/// user says where it is.
fn report_problem(err: String) -> String {
    note(&format!("failed: {err}"));
    let copied = desktop().map(|d| d.join(PROBLEM_FILE)).filter(|to| std::fs::copy(log_path(), to).is_ok());
    match copied {
        Some(_) => format!("{err}. Details are on your Desktop, in \"{PROBLEM_FILE}\": send that file to Cosmo"),
        None => format!("{err}. Details are in {}", log_path().display()),
    }
}

fn run(command: &mut Command) -> Result<String, String> {
    let name = command.get_program().to_string_lossy().into_owned();
    let output = crate::stems::no_window(command).stdin(Stdio::null()).output().map_err(|e| format!("{name}: {e}"))?;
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

/// The hash on certutil's second line (older versions put spaces in it).
fn certutil_hash(output: &str) -> Option<String> {
    let hash: String = output.lines().nth(1)?.split_whitespace().collect();
    (hash.len() == 64).then_some(hash)
}

fn sha256(file: &Path) -> Result<String, String> {
    let hash = if cfg!(windows) {
        certutil_hash(&run(Command::new("certutil").arg("-hashfile").arg(file).arg("SHA256"))?)
    } else {
        run(Command::new("shasum").args(["-a", "256"]).arg(file))?.split_whitespace().next().map(str::to_owned)
    };
    hash.ok_or_else(|| "can't read the checksum".to_owned())
}

/// Downloads and checks the release. Mac: puts it where `app` is (until the
/// last step the installed app is untouched). Windows: returns the
/// installer, which the helper runs once the app has quit.
fn install(release: &Download, app: &Path) -> Result<Option<PathBuf>, String> {
    let dir = staging(app);
    let _ = std::fs::create_dir_all(rofloxbox_library::data_dir());
    let _ = std::fs::write(log_path(), "");
    note(&format!(
        "{} {} on {} {}, updating with {}",
        crate::APP_NAME,
        crate::VERSION,
        std::env::consts::OS,
        std::env::consts::ARCH,
        release.name
    ));
    note(&format!("running from {}", app.display()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| format!("can't write to {}: {e}", dir.display()))?;
    let file = dir.join(if cfg!(windows) { "setup.exe" } else { "update.zip" });
    let sums = dir.join("sums.txt");
    note("downloading");
    download(&release.file, &file)?;
    download(&release.sums, &sums)?;
    note("checking the checksum");
    let sums = std::fs::read_to_string(&sums).map_err(|e| e.to_string())?;
    let hash = sha256(&file)?;
    if !listed_sum(&sums, &release.name).is_some_and(|sum| sum.eq_ignore_ascii_case(&hash)) {
        return Err("the download doesn't match its checksum".to_owned());
    }
    if cfg!(windows) {
        note("ready: the installer runs when the app quits");
        return Ok(Some(file));
    }
    note("unpacking");
    run(Command::new("ditto").args(["-x", "-k"]).arg(&file).arg(&dir))?;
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
    note("swapping the app");
    swap(&new, app, &dir.join("old.app"))?;
    note("swapped: the new app opens when this one quits");
    Ok(None)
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
    fn finds_the_download_and_its_checksum() {
        let asset = |n: &str| serde_json::json!({"name": n, "browser_download_url": format!("https://x/{n}")});
        let mut json = serde_json::json!({"assets": [asset("R-0.2-macos.dmg"), asset("R-0.2-macos.zip")]});
        // Without checksums there is nothing to install.
        assert_eq!(find_download(&json, "-macos.zip"), None);
        let list = json["assets"].as_array_mut().unwrap();
        list.push(asset("SHA256SUMS.txt"));
        list.push(asset("R-0.2-windows-x64-setup.exe"));
        assert_eq!(find_download(&json, "-macos.zip").unwrap().file, "https://x/R-0.2-macos.zip");
        assert_eq!(find_download(&json, "-windows-x64-setup.exe").unwrap().name, "R-0.2-windows-x64-setup.exe");
        let sums = "aaa  R-0.2-macos.dmg\nbbb  R-0.2-macos.zip\n";
        assert_eq!(listed_sum(sums, "R-0.2-macos.zip"), Some("bbb"));
        assert_eq!(listed_sum(sums, "other.zip"), None);
    }

    #[test]
    fn reads_certutils_checksum() {
        let hash = "ab".repeat(32);
        let output = format!("SHA256 hash of x.exe:\r\n{hash}\r\nCertUtil: -hashfile command completed successfully.");
        assert_eq!(certutil_hash(&output), Some(hash.clone()));
        // Older versions put a space between the bytes.
        let spaced = hash.as_bytes().chunks(2).map(|c| std::str::from_utf8(c).unwrap()).collect::<Vec<_>>().join(" ");
        assert_eq!(certutil_hash(&format!("header\n{spaced}\nend")), Some(hash));
        assert_eq!(certutil_hash("header\nnope\nend"), None);
    }

    #[test]
    fn the_windows_helper_has_no_double_quotes() {
        // It goes to PowerShell as one quoted argument.
        assert!(!WINDOWS_HELPER.contains('"'));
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
