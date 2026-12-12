use std::backtrace::Backtrace;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;

use tauri::plugin::TauriPlugin;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

const LOG_NAME: &str = "lisync";

const RUNNING_MARKER: &str = "running";

pub fn plugin<R: Runtime>() -> TauriPlugin<R> {
    tauri_plugin_log::Builder::new()
        .clear_targets()
        .targets([
            Target::new(TargetKind::Stderr),
            Target::new(TargetKind::LogDir {
                file_name: Some(String::from(LOG_NAME)),
            }),
        ])
        .level(log::LevelFilter::Info)
        .max_file_size(1_000_000)
        .rotation_strategy(RotationStrategy::KeepSome(1))
        .timezone_strategy(TimezoneStrategy::UseLocal)
        .build()
}

pub fn log_panics() {
    std::panic::set_hook(Box::new(|info| {
        let report = format!("{info}\n{}", Backtrace::force_capture());
        if log::max_level() == log::LevelFilter::Off {
            eprintln!("{report}");
        } else {
            log::error!("{report}");
        }
    }));
}

pub fn start(app: &AppHandle) -> Option<String> {
    let webview = tauri::webview_version().unwrap_or_default();
    log::info!(
        "LiSync {} on {} {}, webview {webview}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
    );
    let folder = app.path().app_log_dir().ok()?;
    let marker = folder.join(RUNNING_MARKER);
    let crashed = marker.exists();
    if crashed {
        log::warn!("The last run of LiSync ended without closing");
    }
    if let Err(error) = fs::create_dir_all(&folder).and_then(|()| fs::write(&marker, "")) {
        log::error!("Could not mark LiSync as running: {error}");
    }
    crashed.then(|| log_file(folder).display().to_string())
}

pub fn closed(app: &AppHandle) {
    let Ok(folder) = app.path().app_log_dir() else {
        return;
    };
    if let Err(error) = fs::remove_file(folder.join(RUNNING_MARKER))
        && error.kind() != ErrorKind::NotFound
    {
        log::error!("Could not mark LiSync as closed: {error}");
    }
}

fn log_file(folder: PathBuf) -> PathBuf {
    folder.join(format!("{LOG_NAME}.log"))
}
