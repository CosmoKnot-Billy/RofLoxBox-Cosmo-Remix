//! Stream output: small plain files for stream graphics, overlays and other
//! apps (OBS can read a text file into a text source). Off until a folder is
//! chosen in Preferences → Streaming.
//!
//! - `now-playing.json` / `now-playing.txt`: what the audience hears, rewritten
//!   only when it changes. `{"tracks":[{"deck":1,"title":"Artist – Title"}]}`
//! - `flags.json`: the Marker times of the current recording,
//!   `[{"time":<seconds>,"deck":<deck heard or null>}]`.
//! - A deck's Hide button swaps a track's name for "ID – ID", remembered per file.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use eframe::egui::{self, RichText, Ui};

use super::RofLoxBoxApp;

/// Quieter than this in the mix is not something the audience hears.
const AUDIBLE: f32 = 0.05;

/// What a hidden track reads as.
const HIDDEN_TITLE: &str = "ID – ID";

fn hidden_list() -> PathBuf {
    crate::config::data_dir().join("hidden-tracks.txt")
}

pub(super) struct StreamOutput {
    pub(super) hidden: HashSet<PathBuf>,
    /// The last now-playing text written, so an unchanged frame writes nothing.
    written: String,
}

impl Default for StreamOutput {
    fn default() -> Self {
        let list = std::fs::read_to_string(hidden_list()).unwrap_or_default();
        StreamOutput { hidden: list.lines().map(PathBuf::from).collect(), written: String::new() }
    }
}

impl StreamOutput {
    pub(super) fn toggle(&mut self, path: PathBuf) {
        if !self.hidden.remove(&path) {
            self.hidden.insert(path);
        }
        self.save_hidden();
    }

    fn save_hidden(&self) {
        let list: Vec<_> = self.hidden.iter().filter_map(|p| p.to_str()).collect();
        let _ = std::fs::write(hidden_list(), list.join("\n"));
    }
}

/// Writes `text` to `dir/name` through a temporary file, so a reader never sees half of it.
fn write_atomic(dir: &Path, name: &str, text: &str) -> bool {
    let tmp = dir.join(format!("{name}.tmp"));
    std::fs::write(&tmp, text).and_then(|_| std::fs::rename(&tmp, dir.join(name))).is_ok()
}

impl RofLoxBoxApp {
    /// The chosen output folder, when it is on and still there.
    fn stream_dir(&self) -> Option<PathBuf> {
        self.config.prefs.stream_folder.clone().filter(|d| d.is_dir())
    }

    /// Whether this track's name is hidden (the Hide button is on and it was pressed).
    pub(super) fn track_hidden(&self, path: &Path) -> bool {
        self.config.prefs.stream_hide_button && self.stream_out.hidden.contains(path)
    }

    /// Call every frame: writes `now-playing.*` when what's audible changes.
    pub(super) fn write_now_playing(&mut self) {
        if !self.config.prefs.stream_now_playing {
            return;
        }
        let Some(dir) = self.stream_dir() else { return };
        let tracks: Vec<(usize, String)> = (0..self.deck_count())
            .filter(|&i| self.in_mix(i, AUDIBLE))
            .filter_map(|i| {
                let t = self.decks[i].track.as_ref()?;
                let title = if self.track_hidden(&t.path) {
                    HIDDEN_TITLE.to_string()
                } else if t.artist.is_empty() {
                    t.title.clone()
                } else {
                    format!("{} – {}", t.artist, t.title)
                };
                Some((i + 1, title))
            })
            .collect();
        let list: Vec<_> =
            tracks.iter().map(|(deck, title)| serde_json::json!({ "deck": deck, "title": title })).collect();
        let json = serde_json::json!({ "tracks": list }).to_string();
        if json == self.stream_out.written {
            return;
        }
        let txt = tracks.iter().map(|(_, title)| title.as_str()).collect::<Vec<_>>().join("\n");
        if write_atomic(&dir, "now-playing.json", &json) && write_atomic(&dir, "now-playing.txt", &txt) {
            self.stream_out.written = json;
        }
    }

    /// The Marker times of this recording: `Some(secs)` adds one, `None` starts a new list.
    pub(super) fn write_flag(&self, secs: Option<u64>) {
        if !self.config.prefs.stream_flags {
            return;
        }
        let Some(dir) = self.stream_dir() else { return };
        let file = dir.join("flags.json");
        let mut flags: Vec<serde_json::Value> = match secs {
            Some(_) => std::fs::read_to_string(&file)
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_default(),
            None => Vec::new(),
        };
        if let Some(time) = secs {
            let deck = self.master_deck().map(|d| d + 1);
            flags.push(serde_json::json!({ "time": time, "deck": deck }));
        }
        write_atomic(&dir, "flags.json", &serde_json::Value::Array(flags).to_string());
    }

    /// Preferences → Streaming; returns whether anything changed.
    pub(super) fn stream_prefs(&mut self, ui: &mut Ui) -> bool {
        let before = {
            let p = &self.config.prefs;
            (p.stream_folder.clone(), p.stream_now_playing, p.stream_flags, p.stream_hide_button)
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new("Stream output").strong().size(15.0));
            crate::widgets::help(
                ui,
                "Small files that OBS, overlays or any other app can read. Nothing is written until you choose a folder.",
            );
        });
        match &self.config.prefs.stream_folder {
            Some(folder) => ui.label(folder.display().to_string()),
            None => ui.label(RichText::new("Off: no folder chosen").weak()),
        };
        ui.horizontal(|ui| {
            if ui.button("Choose folder…").clicked()
                && let Some(picked) = rfd::FileDialog::new().set_title("Folder for stream files").pick_folder()
            {
                self.config.prefs.stream_folder = Some(picked);
            }
            if ui.add_enabled(self.config.prefs.stream_folder.is_some(), egui::Button::new("Turn off")).clicked() {
                self.config.prefs.stream_folder = None;
            }
        });
        ui.add_space(6.0);
        let p = &mut self.config.prefs;
        ui.checkbox(&mut p.stream_now_playing, "Now playing")
            .on_hover_text("now-playing.txt and now-playing.json: what the audience hears");
        ui.checkbox(&mut p.stream_flags, "Marker times")
            .on_hover_text("flags.json: when Marker was pressed while recording");
        ui.add_space(6.0);
        ui.label(RichText::new("Decks").strong().size(15.0));
        ui.checkbox(&mut p.stream_hide_button, "Hide button on each deck")
            .on_hover_text("A hidden track reads \"ID – ID\" on the deck and in the files");
        let hidden = self.stream_out.hidden.len();
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Hidden tracks: {hidden}")).weak());
            if ui.add_enabled(hidden > 0, egui::Button::new("Clear list")).clicked() {
                self.stream_out.hidden.clear();
                self.stream_out.save_hidden();
            }
        });
        let p = &self.config.prefs;
        (p.stream_folder.clone(), p.stream_now_playing, p.stream_flags, p.stream_hide_button) != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_replaced_whole_and_leaves_no_temporary() {
        let dir = std::env::temp_dir().join(format!("stream-output-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(write_atomic(&dir, "now-playing.txt", "one"));
        assert!(write_atomic(&dir, "now-playing.txt", "two"));
        assert_eq!(std::fs::read_to_string(dir.join("now-playing.txt")).unwrap(), "two");
        assert!(!dir.join("now-playing.txt.tmp").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
