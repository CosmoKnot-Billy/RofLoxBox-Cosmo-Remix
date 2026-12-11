//! A plain-text report of a recording: which track was heard when, so a person (or an editing tool)
//! can answer "what was playing 20 minutes in?" without reading the session log.
//!
//! Times are counted from the start of the recording's WAV. Only the channel fader counts for
//! "heard" (the crossfader is not looked at).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Result, anyhow};

use crate::decode::TrackAudio;
use crate::session::{Point, Session, Setting, Sources, StemsSource};
use crate::stems::StemLayers;

/// A fader above this counts as audible, and above this as "all the way up".
const AUDIBLE: f64 = 0.05;
const FULL: f64 = 0.9;
/// "Heard at" is listed every this many seconds.
const STEP_SECS: f64 = 60.0;

/// One track as it was heard, in seconds from the start of the recording.
#[derive(Debug, Clone, PartialEq)]
pub struct Heard {
    pub deck: usize,
    pub name: String,
    /// First and last moment it was audible (playing, fader up).
    pub from: f64,
    pub to: f64,
    /// The first time its fader was (nearly) all the way up while it played.
    pub full: Option<f64>,
    pub path: PathBuf,
    /// When (seconds into the recording) the track played through each of its drops while it was heard.
    /// Guessed from the music by RofLoxBox's analysis, so only as good as that guess.
    pub drops: Vec<f64>,
}

/// Where a channel fader stood while a track played: `(from, to, value)` for each stretch (frames).
fn heard_windows(points: &[Point], playing: &[(u64, u64)], end: u64) -> Vec<(u64, u64, f64)> {
    let mut out = Vec::new();
    for (i, point) in points.iter().enumerate() {
        let (a, b) = (point.at, points.get(i + 1).map_or(end, |next| next.at));
        for &(from, to) in playing {
            let (s, e) = (a.max(from), b.min(to));
            if e > s {
                out.push((s, e, point.value));
            }
        }
    }
    out
}

/// Every track that was heard, in the order it first was.
pub fn heard(session: &Session) -> Vec<Heard> {
    let rate = f64::from(session.rate().max(1));
    let end = session.length();
    let mut all: Vec<Heard> = session
        .tracks()
        .into_iter()
        .filter_map(|span| {
            let points = session.lane(Setting::Volume(span.deck));
            let windows = heard_windows(&points, &span.playing, end);
            let up: Vec<_> = windows.iter().filter(|w| w.2 >= AUDIBLE).collect();
            let (first, last) = (up.first()?, up.last()?);
            let name = span.path.file_stem()?.to_string_lossy().into_owned();
            Some(Heard {
                deck: span.deck + 1,
                name,
                from: first.0 as f64 / rate,
                to: last.1 as f64 / rate,
                full: windows.iter().find(|w| w.2 >= FULL).map(|w| w.0 as f64 / rate),
                path: span.path.clone(),
                drops: Vec::new(),
            })
        })
        .collect();
    all.sort_by(|a, b| a.from.total_cmp(&b.from));
    all
}

/// Fills in [`Heard::drops`]: for each track, the moments it played through the places `drops` gives for its
/// file (seconds into the track), found by replaying the set (jumps and tempo changes are followed).
/// shortcut: one entry per pass; a loop that goes over a drop again lists it again, near each other ones merged.
pub fn add_drops(session: &Session, heard: &mut [Heard], drops: &dyn Fn(&Path) -> Vec<f64>) -> Result<()> {
    if heard.iter().all(|h| drops(&h.path).is_empty()) {
        return Ok(());
    }
    let played = session.played_positions()?;
    let rate = f64::from(session.rate().max(1));
    for h in heard.iter_mut() {
        let Some(deck) = played.get(h.deck - 1) else { continue };
        let mut times: Vec<f64> = drops(&h.path)
            .into_iter()
            .flat_map(|d| deck.passes(d))
            .map(|frame| frame as f64 / rate)
            .filter(|t| *t >= h.from - 1.0 && *t <= h.to + 1.0)
            .collect();
        times.sort_by(f64::total_cmp);
        times.dedup_by(|b, a| *b - *a < 5.0);
        h.drops = times;
    }
    Ok(())
}

fn hms(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
}

/// The report. `clock` turns seconds from the start into a time of day, when that is known.
pub fn render(
    title: &str,
    heard: &[Heard],
    markers: &[f64],
    clock: &dyn Fn(f64) -> Option<String>,
    zone: &str,
) -> String {
    let at = |secs: f64| match clock(secs) {
        Some(c) => format!("{}  {c}", hms(secs)),
        None => hms(secs),
    };
    let mut text = format!(
        "SET REPORT: {title}\n\
         Times are counted from the start of the recording (the WAV), as h:mm:ss{}.\n\
         \"in\" = the track became audible, \"full\" = its channel fader first went (nearly) all the way up,\n\
         \"out\" = it stopped being heard. Only the channel faders are looked at, not the crossfader.\n\n",
        if zone.is_empty() {
            String::new()
        } else {
            format!("; the second time is your computer's clock ({zone})")
        }
    );
    text.push_str("TRACKS\n");
    for (i, h) in heard.iter().enumerate() {
        let full = h.full.map_or(String::new(), |f| format!("  full {}", hms(f)));
        text.push_str(&format!(
            "{:>2}  in {}{full}  out {}  deck {}  {}\n",
            i + 1,
            at(h.from),
            hms(h.to),
            h.deck,
            h.name
        ));
    }
    if heard.is_empty() {
        text.push_str("  (no track was heard)\n");
    }
    let end = heard.iter().map(|h| h.to).fold(0.0, f64::max);
    text.push_str("\nHEARD AT (every minute; two tracks means a blend)\n");
    let mut t = 0.0;
    while t <= end {
        let now: Vec<_> =
            heard.iter().filter(|h| h.from <= t && t <= h.to).map(|h| h.name.as_str()).collect();
        let list = if now.is_empty() { "(nothing)".to_owned() } else { now.join("  +  ") };
        text.push_str(&format!("{}  {list}\n", hms(t)));
        t += STEP_SECS;
    }
    if heard.iter().any(|h| !h.drops.is_empty()) {
        text.push_str("\nDROPS (guessed from the music, so check against the video)\n");
        let mut all: Vec<_> = heard.iter().flat_map(|h| h.drops.iter().map(move |d| (*d, h.name.as_str()))).collect();
        all.sort_by(|a, b| a.0.total_cmp(&b.0));
        for (t, name) in all {
            text.push_str(&format!("{}  {name}\n", at(t)));
        }
    }
    if !markers.is_empty() {
        text.push_str("\nMARKERS (Shift+Enter while recording)\n");
        for &m in markers {
            let now: Vec<_> = heard
                .iter()
                .filter(|h| h.from <= m && m <= h.to)
                .map(|h| h.name.as_str())
                .collect();
            text.push_str(&format!("{}  {}\n", at(m), now.join("  +  ")));
        }
    }
    text
}

/// Opens tracks as empty audio: the report needs which file was where, not the sound, so it need not decode
/// every track of a set. shortcut: stems are skipped too; fine while the report only reads faders and loads.
pub struct NamesOnly;

impl Sources for NamesOnly {
    fn track(&mut self, _: &Path) -> Result<Arc<TrackAudio>> {
        Ok(Arc::new(TrackAudio::new(44_100, Vec::new())))
    }
    fn stems(&mut self, _: &StemsSource, _: &TrackAudio) -> Result<Arc<StemLayers>> {
        Err(anyhow!("the report does not open stems"))
    }
}

/// The report of the session at `path`, as text. `clock` and `zone` as in [`render`].
pub fn set_report(
    path: &Path,
    title: &str,
    clock: &dyn Fn(f64) -> Option<String>,
    zone: &str,
) -> Result<String> {
    set_report_with(path, NamesOnly, title, clock, zone, &|_| Vec::new())
}

/// [`set_report`] that also lists when each track's drops (`drops`: seconds into a track, by file) were
/// heard. `sources` must give the real audio of the tracks when `drops` finds any, since the set is replayed.
pub fn set_report_with(
    path: &Path,
    sources: impl Sources + 'static,
    title: &str,
    clock: &dyn Fn(f64) -> Option<String>,
    zone: &str,
    drops: &dyn Fn(&Path) -> Vec<f64>,
) -> Result<String> {
    let session = Session::read(path, sources)?;
    let rate = f64::from(session.rate().max(1));
    let markers: Vec<f64> = session.markers().into_iter().map(|m| m as f64 / rate).collect();
    let mut heard = heard(&session);
    add_drops(&session, &mut heard, drops)?;
    Ok(render(title, &heard, &markers, clock, zone))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fader_decides_when_a_track_is_heard() {
        let points = [
            Point::step(0, 0.0),
            Point::step(100, 0.5),
            Point::step(300, 1.0),
            Point::step(500, 0.0),
        ];
        // Playing from 50, so it is not audible before 100 (fader down) and the fader goes down at 500.
        let windows = heard_windows(&points, &[(50, 700)], 700);
        assert_eq!(windows, [(50, 100, 0.0), (100, 300, 0.5), (300, 500, 1.0), (500, 700, 0.0)]);
        // Paused between 200 and 400.
        let windows = heard_windows(&points, &[(50, 200), (400, 700)], 700);
        assert!(
            windows.contains(&(400, 500, 1.0)) && !windows.iter().any(|w| w.0 >= 200 && w.1 <= 400)
        );
    }

    #[test]
    fn the_report_names_what_was_playing() {
        let heard = vec![
            Heard {
                deck: 1,
                name: "Noisia - Tentacle".into(),
                from: 0.0,
                to: 1260.0,
                full: Some(30.0),
                path: PathBuf::new(),
                drops: vec![1230.0],
            },
            Heard {
                deck: 2,
                name: "Sub Focus - Close".into(),
                from: 1100.0,
                to: 1500.0,
                full: None,
                path: PathBuf::new(),
                drops: Vec::new(),
            },
        ];
        let text = render(
            "Friday",
            &heard,
            &[1200.0],
            &|s| Some(format!("21:{:02}", (s / 60.0) as u32 % 60)),
            "UTC+01:00",
        );
        assert!(
            text.contains("1:00") || text.contains("0:20:00  Noisia - Tentacle  +  Sub Focus"),
            "{text}"
        );
        assert!(
            text.contains(
                "1  in 0:00:00  21:00  full 0:00:30  out 0:21:00  deck 1  Noisia - Tentacle"
            ),
            "{text}"
        );
        assert!(text.contains("0:20:00  21:20  Noisia - Tentacle  +  Sub Focus - Close"), "{text}");
        assert!(text.contains("UTC+01:00"));
        assert!(text.contains("DROPS") && text.contains("0:20:30  21:20  Noisia - Tentacle"), "{text}");
        assert!(text.contains("every minute") && text.contains("0:01:00  Noisia"), "{text}");
    }
}
