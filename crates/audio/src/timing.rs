//! Timing test only (branch `jog-timing-test`, never merged): what happened
//! when, from every thread, in one text file. The caller only puts numbers in
//! a fixed-size queue; a background thread writes them.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::time::Instant;

/// Lines kept in the file at most (about 30 MB).
const MAX_LINES: usize = 1_000_000;

type Event = (Instant, &'static str, [f64; 5]);

struct Log {
    queue: SyncSender<Event>,
    file: PathBuf,
}

static LOG: OnceLock<Log> = OnceLock::new();

/// Starts the file in the first of `folders` that can be written to.
pub fn start(folders: &[PathBuf], header: &str) {
    for folder in folders {
        let file = folder.join("cosmo-jog-timing.txt");
        let Ok(mut out) = std::fs::File::create(&file) else { continue };
        if writeln!(out, "{header}\nms event values").is_err() {
            continue;
        }
        let (queue, events) = sync_channel(16_384);
        let start = Instant::now();
        if LOG.set(Log { queue, file }).is_ok() {
            std::thread::spawn(move || write(std::io::BufWriter::new(out), start, &events));
        }
        return;
    }
}

fn write(mut out: impl Write, start: Instant, events: &Receiver<Event>) {
    let mut lines = 0;
    while let Ok(first) = events.recv() {
        // Everything waiting, then onto the disk: the app quits without notice.
        for (at, name, values) in std::iter::once(first).chain(events.try_iter()) {
            lines += 1;
            if lines > MAX_LINES {
                continue;
            }
            let ms = at.saturating_duration_since(start).as_secs_f64() * 1000.0;
            let [a, b, c, d, e] = values;
            let _ = writeln!(out, "{ms:.2} {name} {a} {b} {c} {d} {e}");
        }
        let _ = out.flush();
    }
}

/// Never blocks; a full queue loses the event.
pub fn note(name: &'static str, values: [f64; 5]) {
    if let Some(log) = LOG.get() {
        let _ = log.queue.try_send((Instant::now(), name, values));
    }
}

/// Milliseconds since `from`, to two decimals.
pub fn ms(from: Instant) -> f64 {
    (from.elapsed().as_secs_f64() * 100_000.0).round() / 100.0
}

pub fn file() -> Option<&'static Path> {
    LOG.get().map(|l| l.file.as_path())
}
