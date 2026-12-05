// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use lisync_core::audio::AudioPlayer;
use lisync_core::lyrics::format_time;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt;

const SEEK_STEP: Duration = Duration::from_secs(5);
const AUDIO_EXTENSIONS: [&str; 5] = ["mp3", "flac", "ogg", "wav", "m4a"];

struct AppState {
    audio: Mutex<Option<AudioPlayer>>,
}

#[tauri::command]
async fn open_audio(app: AppHandle, state: State<'_, AppState>) -> Result<Option<String>, String> {
    let picked = app
        .dialog()
        .file()
        .add_filter("Audio", &AUDIO_EXTENSIONS)
        .blocking_pick_file();
    let path = match picked {
        Some(file) => file.into_path().map_err(|error| error.to_string())?,
        None => return Ok(None),
    };

    let player = AudioPlayer::open(&path).map_err(|error| error.to_string())?;
    player.play();
    *state.audio.lock().unwrap_or_else(PoisonError::into_inner) = Some(player);

    let name = match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    };
    Ok(Some(name))
}

#[tauri::command]
fn toggle_pause(state: State<'_, AppState>) {
    let audio = state.audio.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(player) = audio.as_ref() {
        player.toggle_pause();
    }
}

#[tauri::command]
fn seek_step(forward: bool, state: State<'_, AppState>) -> Result<(), String> {
    let audio = state.audio.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(player) = audio.as_ref() else {
        return Ok(());
    };
    let position = if forward {
        player.position() + SEEK_STEP
    } else {
        player.position().saturating_sub(SEEK_STEP)
    };
    player.seek(position).map_err(|error| error.to_string())
}

#[tauri::command]
fn position(state: State<'_, AppState>) -> String {
    let audio = state.audio.lock().unwrap_or_else(PoisonError::into_inner);
    format_time(audio.as_ref().map_or(Duration::ZERO, AudioPlayer::position))
}

fn main() -> ExitCode {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(AppState {
            audio: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            open_audio,
            toggle_pause,
            seek_step,
            position,
        ]);

    match builder.run(tauri::generate_context!()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}
