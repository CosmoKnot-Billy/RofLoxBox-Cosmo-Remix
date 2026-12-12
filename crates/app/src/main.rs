//! RofLoxBox: a DJ application for rekordbox USB exports.

// Release builds on Windows open no console window next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

/// The name shown to users.
pub const APP_NAME: &str = "RofLoxBox";
/// Cosmo Remix's own version when built as it (packaging/cosmo-remix/VERSION),
/// else 0.<number of commits>.0 (see build.rs).
pub const VERSION: &str = match option_env!("COSMO_REMIX_VERSION") {
    Some(mine) => mine,
    None => env!("ROFLOXBOX_VERSION"),
};

mod analyze;
mod app;
mod artwork;
mod auto_cues;
mod browser;
mod config;
mod convert;
mod controller;
mod deck;
mod effects;
mod layout;
mod library;
mod os_drop;
mod parts;
mod prefs_view;
mod preview;
mod rekordbox_db;
mod rekordbox_save;
mod screen_layout;
mod sections;
mod stems;
mod tour;
mod update;
mod usb_export;
mod usb_import;
mod waveform;
mod waveform_look;
mod widgets;

/// "RB Cosmo Remix 0.1 (RofLoxBox 0.43.0)" when built by
/// scripts/build-cosmo-remix.sh, else roflox's "RofLoxBox 0.54.0".
fn window_title() -> String {
    match (option_env!("COSMO_REMIX_VERSION"), option_env!("RB_VERSION")) {
        (Some(mine), Some(rb)) if !rb.is_empty() => format!("RB Cosmo Remix {mine} (RofLoxBox {rb})"),
        (Some(mine), _) => format!("RB Cosmo Remix {mine}"),
        _ => format!("{APP_NAME} {VERSION}"),
    }
}

/// The app icon for the window, taskbar and Dock: Cosmo Remix's
/// (packaging/cosmo-remix; roflox's is packaging/icon.svg).
fn window_icon() -> eframe::egui::IconData {
    let png = include_bytes!("../../../packaging/cosmo-remix/icon-256.png");
    eframe::icon_data::from_png_bytes(png).unwrap_or_default()
}

fn main() -> eframe::Result {
    // Timing test: the file next to the app, else with the app's data.
    let beside = std::env::current_exe().ok().and_then(|p| Some(p.parent()?.to_path_buf()));
    let folders: Vec<_> = beside.into_iter().chain([config::data_dir()]).collect();
    rofloxbox_audio::timing::start(
        &folders,
        &format!(
            "{} | {} {}\n\
             midi: kind(1 on, 0 off, 2 turn) channel number value | hold/jogmove/nudge/shift/syncshift/settle/play: deck value\n\
             audioN: held coasting following bending playing | audiogap: ms frames | lights: ms sent | ports: ms\n\
             frame: ms since the last one ended, then at: before-midi after-midi before-drawing end\n\
             settings: deck1 deck2 (1 vinyl + 2 sync), zoom seconds, fix, decks",
            window_title(), std::env::consts::OS, std::env::consts::ARCH
        ),
    );
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_inner_size([1440.0, 920.0])
        .with_title(window_title())
        .with_icon(window_icon());
    // Test aid: start in full screen.
    if std::env::var_os("ROFLOXBOX_FULLSCREEN").is_some() {
        viewport = viewport.with_fullscreen(true);
    }
    // Test aid: open the window at "x,y" (for example on another monitor).
    if let Some((x, y)) = std::env::var("ROFLOXBOX_WINDOW_POS")
        .ok()
        .and_then(|p| {
            p.split_once(',').map(|(x, y)| (x.trim().parse::<f32>(), y.trim().parse::<f32>()))
        })
        .and_then(|(x, y)| Some((x.ok()?, y.ok()?)))
    {
        viewport = viewport.with_position([x, y]);
    }
    // Metal on macOS: OpenGL there is translated to Metal on the CPU.
    #[cfg(target_os = "macos")]
    let renderer = eframe::Renderer::Wgpu;
    #[cfg(not(target_os = "macos"))]
    let renderer = eframe::Renderer::Glow;
    let options = eframe::NativeOptions { viewport, renderer, ..Default::default() };
    eframe::run_native(APP_NAME, options, Box::new(|cc| Ok(Box::new(app::RofLoxBoxApp::new(cc)))))
}
