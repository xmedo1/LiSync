// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod crash_log;
mod error;
mod online;
#[cfg(target_os = "linux")]
mod realtime;
mod texts;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use lisync_core::audio::AudioPlayer;
use lisync_core::brackets;
use lisync_core::error::Error;
use lisync_core::history::History;
use lisync_core::json_file;
use lisync_core::library::{AUDIO_EXTENSIONS, Folder, scan};
use lisync_core::lrclib::{Found, rank};
use lisync_core::lyrics::{Details, Lyrics, format_time};
use lisync_core::session::Session;
use lisync_core::settings::{DEFAULT_VOLUME, HeaderTags, SaveLocation, Settings, TitleBar};
use lisync_core::tags::{Cover, FileInfo, read_tags};
use lisync_core::version::is_newer;
use lisync_core::waveform::load_peaks;
use serde::{Deserialize, Serialize};
use tauri::ipc::Response;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindowBuilder, WindowEvent, Wry};
use tauri_plugin_dialog::{
    DialogExt, FileDialogBuilder, MessageDialogBuilder, MessageDialogButtons, MessageDialogKind,
    MessageDialogResult,
};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_window_state::StateFlags;

use crate::error::{AppError, AppResult};
use crate::online::{REPOSITORY, Release, VERSION};
use crate::texts::Texts;

const SAMPLE_LENGTH: Duration = Duration::from_millis(201_500);

// Commands that need both lock `lyrics` first, so two of them can never wait on each other
struct AppState {
    audio: Mutex<Option<AudioPlayer>>,
    lyrics: Mutex<Lyrics>,
    history: Mutex<History<Lyrics>>,
    lrc_path: Mutex<Option<PathBuf>>,
    saved_lrc: Mutex<String>,
    loaded_text: Mutex<String>,
    cover: Mutex<Option<Cover>>,
    song_details: Mutex<Details>,
    song_length: Mutex<Option<Duration>>,
    volume: Mutex<f32>,
    texts: Mutex<Texts>,
    crash_log: Mutex<Option<String>>,
    folder: Mutex<Option<PathBuf>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Serialize)]
struct LineView {
    text: String,
    time: Option<String>,
    seconds: Option<f64>,
    edited: bool,
}

#[derive(Serialize)]
struct PositionView {
    time: String,
    seconds: f64,
    line: Option<usize>,
    paused: bool,
    finished: bool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct DetailsView {
    title: String,
    artist: String,
    album: String,
    lyricist: String,
    synced_by: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LyricsView {
    lines: Vec<LineView>,
    next: usize,
    details: DetailsView,
    can_undo: bool,
    can_redo: bool,
    label_lines: usize,
    bracket_lines: usize,
}

#[derive(Serialize)]
struct FixedTextView {
    text: String,
    lyrics: LyricsView,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SessionView {
    song: Option<SongView>,
    song_error: Option<AppError>,
    lyrics: LyricsView,
}

#[derive(Serialize)]
struct SongView {
    path: PathBuf,
    name: String,
    length: Option<String>,
    title: Option<String>,
    artist: Option<String>,
    cover_type: Option<String>,
    file: FileInfo,
    lyrics: LyricsView,
}

fn lyrics_view(lyrics: &Lyrics, history: &History<Lyrics>) -> LyricsView {
    let mut lines = Vec::new();
    let mut label_lines = 0;
    let mut bracket_lines = 0;
    for line in &lyrics.lines {
        if brackets::is_section_label(&line.text) {
            label_lines += 1;
        } else if brackets::has_brackets(&line.text) {
            bracket_lines += 1;
        }
        lines.push(LineView {
            text: line.text.clone(),
            time: line.time.map(format_time),
            seconds: line.time.map(|time| time.as_secs_f64()),
            edited: line.edited,
        });
    }
    let details = lyrics.details();
    LyricsView {
        lines,
        next: lyrics.next(),
        details: DetailsView {
            title: details.title.clone(),
            artist: details.artist.clone(),
            album: details.album.clone(),
            lyricist: details.lyricist.clone(),
            synced_by: details.synced_by.clone(),
        },
        can_undo: history.can_undo(lyrics),
        can_redo: history.can_redo(lyrics),
        label_lines,
        bracket_lines,
    }
}

// Runs a change to the lyrics and keeps the version from before it for undo
fn change(state: &AppState, apply: impl FnOnce(&mut Lyrics)) -> LyricsView {
    let mut lyrics = lock(&state.lyrics);
    let before = lyrics.clone();
    apply(&mut lyrics);
    let mut history = lock(&state.history);
    if *lyrics != before {
        history.record(before);
    }
    lyrics_view(&lyrics, &history)
}

// Like change(), but a burst of typing is one step to undo
fn change_by_typing(state: &AppState, apply: impl FnOnce(&mut Lyrics)) -> LyricsView {
    let mut lyrics = lock(&state.lyrics);
    let before = lyrics.clone();
    apply(&mut lyrics);
    let mut history = lock(&state.history);
    if *lyrics != before {
        history.record_typing(before, Instant::now());
    }
    lyrics_view(&lyrics, &history)
}

// Dialogs belong to the window: without it, Linux freezes the window and Windows can hide them under it
fn message_dialog(app: &AppHandle, message: String) -> MessageDialogBuilder<Wry> {
    let dialog = app.dialog().message(message);
    match app.get_webview_window("main") {
        Some(window) => dialog.parent(&window),
        None => dialog,
    }
}

fn file_dialog(app: &AppHandle) -> FileDialogBuilder<Wry> {
    let dialog = app.dialog().file();
    match app.get_webview_window("main") {
        Some(window) => dialog.set_parent(&window),
        None => dialog,
    }
}

fn pick_file(app: &AppHandle, filter: &str, extensions: &[&str]) -> AppResult<Option<PathBuf>> {
    let picked = file_dialog(app)
        .add_filter(filter, extensions)
        .blocking_pick_file();
    match picked {
        Some(file) => {
            let path = file.into_path().map_err(AppError::unexpected)?;
            Ok(Some(path))
        }
        None => Ok(None),
    }
}

fn pick_folder(app: &AppHandle) -> AppResult<Option<PathBuf>> {
    match file_dialog(app).blocking_pick_folder() {
        Some(folder) => {
            let path = folder.into_path().map_err(AppError::unexpected)?;
            Ok(Some(path))
        }
        None => Ok(None),
    }
}

#[tauri::command]
async fn waveform(state: State<'_, AppState>) -> AppResult<Vec<[f32; 2]>> {
    let path = match lock(&state.audio).as_ref() {
        Some(player) => player.path().to_path_buf(),
        None => return Ok(Vec::new()),
    };
    // Decoding a whole song takes a moment, so it runs on its own thread and the window keeps working
    let peaks = tauri::async_runtime::spawn_blocking(move || load_peaks(&path))
        .await
        .map_err(AppError::unexpected)?;
    peaks.map_err(AppError::from)
}

#[tauri::command]
async fn open_folder(
    path: Option<PathBuf>,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<Folder>> {
    let path = match path {
        Some(path) => path,
        None => match pick_folder(&app)? {
            Some(path) => path,
            None => return Ok(None),
        },
    };
    let folder = scan_in_background(path.clone()).await?;
    *lock(&state.folder) = Some(path);
    Ok(Some(folder))
}

#[tauri::command]
async fn scan_folder(state: State<'_, AppState>) -> AppResult<Option<Folder>> {
    let Some(path) = lock(&state.folder).clone() else {
        return Ok(None);
    };
    scan_in_background(path).await.map(Some)
}

async fn scan_in_background(path: PathBuf) -> AppResult<Folder> {
    let folder = tauri::async_runtime::spawn_blocking(move || scan(&path))
        .await
        .map_err(AppError::unexpected)?;
    folder.map_err(AppError::from)
}

fn config_file(app: &AppHandle, name: &str) -> AppResult<PathBuf> {
    let folder = app.path().config_dir()?;
    Ok(folder.join("LiSync").join(name))
}

fn settings_path(app: &AppHandle) -> AppResult<PathBuf> {
    config_file(app, "settings.json")
}

fn session_path(app: &AppHandle) -> AppResult<PathBuf> {
    config_file(app, "session.json")
}

fn current_settings(app: &AppHandle) -> Settings {
    settings_path(app)
        .ok()
        .and_then(|path| Settings::load(&path).ok())
        .unwrap_or_default()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LoadedSettings {
    settings: Settings,
    damaged: bool,
    damaged_copy: Option<String>,
}

#[tauri::command]
fn load_settings(app: AppHandle) -> AppResult<LoadedSettings> {
    let path = settings_path(&app)?;
    let mut loaded = match Settings::load(&path) {
        Ok(settings) => LoadedSettings {
            settings,
            damaged: false,
            damaged_copy: None,
        },
        Err(Error::BadJson { .. }) => LoadedSettings {
            settings: Settings::default(),
            damaged: true,
            damaged_copy: put_aside(&path).map(|copy| copy.display().to_string()),
        },
        Err(error) => return Err(error.into()),
    };
    loaded.settings.volume = loaded.settings.start_volume();
    Ok(loaded)
}

fn put_aside(path: &Path) -> Option<PathBuf> {
    let copy = path.with_extension("damaged.json");
    fs::rename(path, &copy).ok()?;
    Some(copy)
}

#[tauri::command]
fn save_settings(settings: Settings, app: AppHandle) -> AppResult<()> {
    settings.save(&settings_path(&app)?).map_err(AppError::from)
}

#[tauri::command]
fn reset_settings(app: AppHandle) -> AppResult<Settings> {
    let settings = Settings::default();
    settings.save(&settings_path(&app)?)?;
    Ok(settings)
}

#[tauri::command]
async fn open_audio(
    path: Option<PathBuf>,
    breaks: bool,
    offer_lrc: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<SongView>> {
    let path = match path {
        Some(path) => path,
        None => match pick_file(&app, &texts(&app).audio_files, &AUDIO_EXTENSIONS)? {
            Some(path) => path,
            None => return Ok(None),
        },
    };

    let mut song = load_song(&path, &state, &current_settings(&app))?;
    let has_lyrics = !lock(&state.lyrics).lines.is_empty();
    if offer_lrc
        && !has_lyrics
        && let Some(file) = lyrics_next_to(&path)
        && wants_lyrics_next_to_song(&app, &file)
        && let Ok(lyrics) = load_lyrics(&file, breaks, &state)
    {
        song.lyrics = lyrics;
    }
    Ok(Some(song))
}

#[tauri::command]
async fn open_folder_song(
    path: PathBuf,
    breaks: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<SongView>> {
    if !may_lose_changes(&app, &state)? {
        return Ok(None);
    }
    let mut song = load_song(&path, &state, &current_settings(&app))?;
    match lyrics_next_to(&path).map(|file| load_lyrics(&file, breaks, &state)) {
        Some(Ok(_)) => {}
        Some(Err(error)) => {
            log::warn!("Could not read the lyrics next to the song: {error:?}");
            clear_for_another_song(&state);
        }
        None => clear_for_another_song(&state),
    }
    let lyrics = lock(&state.lyrics);
    let mut history = lock(&state.history);
    history.clear();
    song.lyrics = lyrics_view(&lyrics, &history);
    Ok(Some(song))
}

fn clear_for_another_song(state: &AppState) {
    lock(&state.lyrics).clear();
    lock(&state.saved_lrc).clear();
    lock(&state.loaded_text).clear();
}

fn lyrics_next_to(song: &Path) -> Option<PathBuf> {
    let lrc = song.with_extension("lrc");
    let txt = song.with_extension("txt");
    if lrc.is_file() {
        Some(lrc)
    } else if txt.is_file() {
        Some(txt)
    } else {
        None
    }
}

fn wants_lyrics_next_to_song(app: &AppHandle, file: &Path) -> bool {
    let texts = texts(app);
    let is_lrc = file
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("lrc"));
    let (title, message) = if is_lrc {
        (texts.lrc_found_title, texts.lrc_found_message)
    } else {
        (texts.txt_found_title, texts.txt_found_message)
    };
    message_dialog(app, message.replace("{name}", &file_name(file)))
        .title(title)
        .buttons(MessageDialogButtons::OkCancelCustom(
            texts.open,
            texts.not_now,
        ))
        .blocking_show()
}

fn texts(app: &AppHandle) -> Texts {
    lock(&app.state::<AppState>().texts).clone()
}

#[tauri::command]
fn set_texts(texts: Texts, state: State<'_, AppState>) {
    *lock(&state.texts) = texts;
}

fn file_name(path: &Path) -> String {
    match path.file_name() {
        Some(name) => name.to_string_lossy().into_owned(),
        None => path.display().to_string(),
    }
}

fn load_song(path: &Path, state: &AppState, settings: &Settings) -> AppResult<SongView> {
    let player = AudioPlayer::open(path)?;
    player.set_volume(*lock(&state.volume));
    let tags = read_tags(path, &settings.artists).unwrap_or_default();
    let length = player.duration().or(tags.length);
    *lock(&state.song_length) = length;
    *lock(&state.audio) = Some(player);
    *lock(&state.lrc_path) = Some(path.with_extension("lrc"));

    let cover_type = tags.cover.as_ref().map(|cover| cover.mime_type.clone());
    *lock(&state.cover) = tags.cover;
    let details = Details {
        title: tags.title.clone().unwrap_or_default(),
        artist: tags.artist.clone().unwrap_or_default(),
        album: tags.album.unwrap_or_default(),
        lyricist: tags.lyricist.unwrap_or_default(),
        synced_by: settings.synced_by.clone(),
    };
    let previous = lock(&state.song_details).clone();
    let lyrics = change(state, |lyrics| {
        if previous == Details::default() {
            lyrics.fill_details(&details);
        } else {
            lyrics.replace_song_details(&previous, &details);
        }
    });
    *lock(&state.song_details) = details;
    Ok(SongView {
        path: path.to_path_buf(),
        name: file_name(path),
        length: length.map(format_time),
        title: tags.title,
        artist: tags.artist,
        cover_type,
        file: tags.file,
        lyrics,
    })
}

#[tauri::command]
async fn open_lyrics(
    path: Option<PathBuf>,
    breaks: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<LyricsView>> {
    if !may_lose_changes(&app, &state)? {
        return Ok(None);
    }
    let path = match path {
        // A dropped file that is neither a song nor lyrics isn't a folder either
        Some(path) if !path.is_dir() => return Ok(None),
        Some(path) => path,
        None => match pick_folder(&app)? {
            Some(path) => path,
            None => return Ok(None),
        },
    };

    load_lyrics(&path, breaks, &state).map(Some)
}

fn load_lyrics(path: &Path, breaks: bool, state: &AppState) -> AppResult<LyricsView> {
    Ok(use_lyrics(Lyrics::load(path)?, breaks, state))
}

fn use_lyrics(mut loaded: Lyrics, breaks: bool, state: &AppState) -> LyricsView {
    if !breaks {
        loaded.remove_breaks();
    }
    loaded.fill_details(&lock(&state.song_details));
    let saved_lrc = loaded.to_lrc();
    let loaded_text = text_of(&loaded);
    let view = change(state, |lyrics| *lyrics = loaded);
    *lock(&state.saved_lrc) = saved_lrc;
    *lock(&state.loaded_text) = loaded_text;
    view
}

fn text_of(lyrics: &Lyrics) -> String {
    let lines: Vec<&str> = lyrics.lines.iter().map(|line| line.text.as_str()).collect();
    lines.join("\n")
}

#[tauri::command]
async fn reopen_last_song(
    breaks: bool,
    app: AppHandle,
    state: State<'_, AppState>,
) -> AppResult<Option<SessionView>> {
    let session: Option<Session> =
        json_file::load(&session_path(&app)?).map_err(|error| AppError::BadSession {
            detail: error.to_string(),
        })?;
    let Some(session) = session else {
        return Ok(None);
    };

    let (song, song_error) = match &session.audio_path {
        Some(path) => match load_song(path, &state, &current_settings(&app)) {
            Ok(song) => (Some(song), None),
            Err(error) => (None, Some(error)),
        },
        None => (None, None),
    };
    let saved = session.saved;
    *lock(&state.folder) = session.folder.clone();
    let mut lyrics = lock(&state.lyrics);
    *lyrics = session.into_lyrics();
    if !breaks {
        lyrics.remove_breaks();
    }
    *lock(&state.saved_lrc) = if saved {
        lyrics.to_lrc()
    } else {
        String::new()
    };
    let mut history = lock(&state.history);
    history.clear();
    Ok(Some(SessionView {
        song,
        song_error,
        lyrics: lyrics_view(&lyrics, &history),
    }))
}

fn save_session(app: &AppHandle, state: &AppState) -> AppResult<()> {
    let path = session_path(app)?;
    if !current_settings(app).reopen_last_song {
        return json_file::delete(&path).map_err(AppError::from);
    }
    let audio_path = lock(&state.audio)
        .as_ref()
        .map(|player| player.path().to_path_buf());
    let saved = !has_unsaved_changes(state);
    let folder = lock(&state.folder).clone();
    let session = Session::new(audio_path, folder, &lock(&state.lyrics), saved);
    json_file::save(&path, &session).map_err(AppError::from)
}

// Called shortly after every change, so a crash loses at most a moment of work
#[tauri::command]
fn keep_session(app: AppHandle, state: State<'_, AppState>) {
    if let Err(error) = save_session(&app, &state) {
        log::error!("Could not save the session: {error:?}");
    }
}

#[tauri::command]
async fn search_lrclib(
    title: String,
    artist: String,
    state: State<'_, AppState>,
) -> AppResult<Vec<Found>> {
    let song_seconds = lock(&state.song_length).map(|length| length.as_secs_f64());
    let records =
        tauri::async_runtime::spawn_blocking(move || online::search_lrclib(&title, &artist))
            .await
            .map_err(AppError::unexpected)??;
    Ok(rank(records, song_seconds))
}

#[tauri::command]
fn use_found_lyrics(
    text: String,
    synced: bool,
    breaks: bool,
    state: State<'_, AppState>,
) -> LyricsView {
    let lyrics = if synced {
        Lyrics::from_lrc(&text)
    } else {
        Lyrics::from_text(&text)
    };
    use_lyrics(lyrics, breaks, &state)
}

#[tauri::command]
async fn check_update() -> AppResult<Option<Release>> {
    let release = tauri::async_runtime::spawn_blocking(online::latest_release)
        .await
        .map_err(AppError::unexpected)??;
    Ok(is_newer(&release.version, VERSION).then_some(release))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
enum Link {
    Repository,
    Releases,
}

#[tauri::command]
fn open_link(link: Link, app: AppHandle) -> AppResult<()> {
    let url = match link {
        Link::Repository => REPOSITORY.to_string(),
        Link::Releases => format!("{REPOSITORY}/releases/latest"),
    };
    app.opener()
        .open_url(url, None::<&str>)
        .map_err(AppError::unexpected)
}

// The log file's path when the last run ended in a crash, once
#[tauri::command]
fn last_crash(state: State<'_, AppState>) -> Option<String> {
    lock(&state.crash_log).take()
}

#[tauri::command]
fn preview_lrc_header(tags: HeaderTags, sample: Details, state: State<'_, AppState>) -> String {
    let lyrics = lock(&state.lyrics);
    if lock(&state.audio).is_some() {
        lyrics.lrc_header(&tags, *lock(&state.song_length))
    } else {
        Lyrics::from_parts(Vec::new(), sample, 0).lrc_header(&tags, Some(SAMPLE_LENGTH))
    }
}

#[tauri::command]
fn close_audio(state: State<'_, AppState>) -> LyricsView {
    *lock(&state.audio) = None;
    *lock(&state.lrc_path) = None;
    *lock(&state.cover) = None;
    *lock(&state.song_length) = None;
    let previous = std::mem::take(&mut *lock(&state.song_details));
    change(&state, |lyrics| {
        lyrics.replace_song_details(&previous, &Details::default());
    })
}

#[tauri::command]
fn cover(state: State<'_, AppState>) -> Response {
    let data = match lock(&state.cover).as_ref() {
        Some(cover) => cover.data.clone(),
        None => Vec::new(),
    };
    Response::new(data)
}

#[tauri::command]
fn toggle_pause(state: State<'_, AppState>) -> AppResult<()> {
    let audio = lock(&state.audio);
    if let Some(player) = audio.as_ref() {
        player.toggle_pause()?;
    }
    Ok(())
}

#[tauri::command]
fn set_volume(volume: f32, state: State<'_, AppState>) {
    *lock(&state.volume) = volume;
    if let Some(player) = lock(&state.audio).as_ref() {
        player.set_volume(volume);
    }
}

#[tauri::command]
fn set_speed(speed: f32, state: State<'_, AppState>) {
    if let Some(player) = lock(&state.audio).as_ref() {
        player.set_speed(speed);
    }
}

#[tauri::command]
fn seek_step(forward: bool, step_ms: u64, state: State<'_, AppState>) -> AppResult<()> {
    let audio = lock(&state.audio);
    let Some(player) = audio.as_ref() else {
        return Ok(());
    };
    let step = Duration::from_millis(step_ms);
    let position = if forward {
        player.position().saturating_add(step)
    } else {
        player.position().saturating_sub(step)
    };
    player.seek(position).map_err(AppError::from)
}

#[tauri::command]
fn seek_to(seconds: f64, state: State<'_, AppState>) -> AppResult<()> {
    let position = Duration::try_from_secs_f64(seconds).map_err(AppError::unexpected)?;
    let audio = lock(&state.audio);
    if let Some(player) = audio.as_ref() {
        player.seek(position)?;
    }
    Ok(())
}

#[tauri::command]
fn position(state: State<'_, AppState>) -> PositionView {
    let lyrics = lock(&state.lyrics);
    let audio = lock(&state.audio);
    let time = audio.as_ref().map_or(Duration::ZERO, AudioPlayer::position);
    PositionView {
        time: format_time(time),
        line: lyrics.line_at(time),
        seconds: time.as_secs_f64(),
        paused: audio.as_ref().is_none_or(AudioPlayer::is_paused),
        finished: audio.as_ref().is_some_and(AudioPlayer::is_finished),
    }
}

#[tauri::command]
fn stamp(reaction_ms: u64, state: State<'_, AppState>) -> LyricsView {
    let reaction = Duration::from_millis(reaction_ms);
    let position = lock(&state.audio)
        .as_ref()
        .map(|player| player.position().saturating_sub(reaction));
    change(&state, |lyrics| {
        if let Some(position) = position {
            lyrics.stamp_next(position);
        }
    })
}

#[tauri::command]
fn unstamp(state: State<'_, AppState>) -> AppResult<LyricsView> {
    let mut start = None;
    let view = change(&state, |lyrics| start = lyrics.unstamp());
    if let Some(start) = start
        && let Some(player) = lock(&state.audio).as_ref()
    {
        player.seek(start)?;
    }
    Ok(view)
}

#[tauri::command]
fn move_next(forward: bool, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.move_next(forward))
}

#[tauri::command]
fn set_next(index: usize, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.set_next(index))
}

#[tauri::command]
fn edit_line(index: usize, text: String, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.edit_line(index, &text))
}

#[tauri::command]
fn insert_line(index: usize, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.insert_line(index))
}

#[tauri::command]
fn delete_line(index: usize, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.delete_line(index))
}

#[tauri::command]
fn split_line(
    index: usize,
    first: String,
    second: String,
    state: State<'_, AppState>,
) -> LyricsView {
    change(&state, |lyrics| lyrics.split_line(index, &first, &second))
}

#[tauri::command]
fn join_with_next(index: usize, state: State<'_, AppState>) -> LyricsView {
    change(&state, |lyrics| lyrics.join_with_next(index))
}

#[tauri::command]
fn checkpoint(state: State<'_, AppState>) {
    let lyrics = lock(&state.lyrics);
    lock(&state.history).record(lyrics.clone());
}

#[tauri::command]
fn set_time(index: usize, seconds: f64, state: State<'_, AppState>) -> AppResult<LyricsView> {
    let time = Duration::try_from_secs_f64(seconds).map_err(AppError::unexpected)?;
    let mut lyrics = lock(&state.lyrics);
    lyrics.set_time(index, time);
    Ok(lyrics_view(&lyrics, &lock(&state.history)))
}

#[tauri::command]
fn set_text(text: String, breaks: bool, state: State<'_, AppState>) -> LyricsView {
    change_by_typing(&state, |lyrics| {
        lyrics.set_text(&text);
        if !breaks {
            lyrics.remove_breaks();
        }
    })
}

// Like typed text, but always a step of its own to undo
fn set_fixed_text(text: String, breaks: bool, state: &AppState) -> FixedTextView {
    let lyrics = change(state, |lyrics| {
        lyrics.set_text(&text);
        if !breaks {
            lyrics.remove_breaks();
        }
    });
    FixedTextView { text, lyrics }
}

#[tauri::command]
fn remove_section_labels(text: &str, breaks: bool, state: State<'_, AppState>) -> FixedTextView {
    set_fixed_text(brackets::remove_section_labels(text), breaks, &state)
}

#[tauri::command]
fn brackets_to_parentheses(text: &str, breaks: bool, state: State<'_, AppState>) -> FixedTextView {
    set_fixed_text(brackets::to_parentheses(text), breaks, &state)
}

#[tauri::command]
fn clear_lyrics(state: State<'_, AppState>) -> LyricsView {
    change(&state, Lyrics::clear)
}

#[tauri::command]
fn remove_empty_lines(state: State<'_, AppState>) -> LyricsView {
    change(&state, Lyrics::remove_breaks)
}

#[tauri::command]
fn set_details(
    title: String,
    artist: String,
    album: String,
    lyricist: String,
    synced_by: String,
    state: State<'_, AppState>,
) -> LyricsView {
    let details = Details {
        title,
        artist,
        album,
        lyricist,
        synced_by,
    };
    change_by_typing(&state, |lyrics| lyrics.set_details(details))
}

#[tauri::command]
fn undo(state: State<'_, AppState>) -> LyricsView {
    let mut lyrics = lock(&state.lyrics);
    let mut history = lock(&state.history);
    history.undo(&mut lyrics);
    lyrics_view(&lyrics, &history)
}

#[tauri::command]
fn redo(state: State<'_, AppState>) -> LyricsView {
    let mut lyrics = lock(&state.lyrics);
    let mut history = lock(&state.history);
    history.redo(&mut lyrics);
    lyrics_view(&lyrics, &history)
}

#[tauri::command]
fn shift_from(index: usize, later: bool, step_ms: u64, state: State<'_, AppState>) -> LyricsView {
    let step = Duration::from_millis(step_ms);
    change(&state, |lyrics| lyrics.shift_from(index, later, step))
}

#[tauri::command]
fn nudge(index: usize, later: bool, step_ms: u64, state: State<'_, AppState>) -> LyricsView {
    let step = Duration::from_millis(step_ms);
    change(&state, |lyrics| lyrics.nudge(index, later, step))
}

#[tauri::command]
async fn save_lrc(app: AppHandle, state: State<'_, AppState>) -> AppResult<Option<String>> {
    save(&app, &state)
}

fn save(app: &AppHandle, state: &AppState) -> AppResult<Option<String>> {
    let Some(next_to_song) = lock(&state.lrc_path).clone() else {
        return Err(AppError::NoAudioFile);
    };
    let (without_time, out_of_order) = {
        let lyrics = lock(&state.lyrics);
        (lyrics.lines_without_time(), lyrics.lines_out_of_order())
    };
    if !may_save_as_it_is(app, without_time, out_of_order) {
        return Ok(None);
    }
    let settings = current_settings(app);
    let path = match settings.save_location {
        SaveLocation::NextToSong => {
            if settings.ask_before_replacing
                && next_to_song.exists()
                && !may_replace(app, &next_to_song)
            {
                return Ok(None);
            }
            next_to_song
        }
        SaveLocation::AskEveryTime => match pick_save_path(app, &next_to_song)? {
            Some(path) => path,
            None => return Ok(None),
        },
    };

    let lyrics = lock(&state.lyrics);
    let length = *lock(&state.song_length);
    lyrics.save_lrc(&path, &settings.header_tags, length)?;
    *lock(&state.saved_lrc) = lyrics.to_lrc();
    Ok(Some(path.display().to_string()))
}

fn may_save_as_it_is(app: &AppHandle, without_time: usize, out_of_order: usize) -> bool {
    let texts = texts(app);
    let mut problems = Vec::new();
    if without_time > 0 {
        let count = without_time.to_string();
        problems.push(texts.lines_without_time.replace("{count}", &count));
    }
    if out_of_order > 0 {
        let count = out_of_order.to_string();
        problems.push(texts.lines_out_of_order.replace("{count}", &count));
    }
    if problems.is_empty() {
        return true;
    }
    message_dialog(app, problems.join("\n"))
        .title(texts.save_anyway_title)
        .kind(MessageDialogKind::Warning)
        .buttons(MessageDialogButtons::OkCancelCustom(
            texts.save_anyway,
            texts.cancel,
        ))
        .blocking_show()
}

fn may_replace(app: &AppHandle, path: &Path) -> bool {
    let texts = texts(app);
    let message = texts.replace_message.replace("{name}", &file_name(path));
    message_dialog(app, message)
        .title(texts.replace_title)
        .buttons(MessageDialogButtons::OkCancelCustom(
            texts.replace,
            texts.cancel,
        ))
        .blocking_show()
}

fn pick_save_path(app: &AppHandle, suggested: &Path) -> AppResult<Option<PathBuf>> {
    let mut dialog = file_dialog(app).add_filter("LRC", &["lrc"]);
    if let Some(folder) = suggested.parent() {
        dialog = dialog.set_directory(folder);
    }
    if let Some(name) = suggested.file_name() {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    match dialog.blocking_save_file() {
        Some(file) => {
            let path = file.into_path().map_err(AppError::unexpected)?;
            Ok(Some(path))
        }
        None => Ok(None),
    }
}

fn has_unsaved_changes(state: &AppState) -> bool {
    let lyrics = lock(&state.lyrics);
    let synced = lyrics.lines.iter().any(|line| line.time.is_some());
    synced && lyrics.to_lrc() != *lock(&state.saved_lrc)
}

fn loses_unsynced_text(app: &AppHandle, state: &AppState) -> bool {
    if current_settings(app).reopen_last_song {
        return false;
    }
    let lyrics = lock(&state.lyrics);
    let typed = lyrics.lines.iter().any(|line| !line.text.trim().is_empty());
    let synced = lyrics.lines.iter().any(|line| line.time.is_some());
    typed && !synced && text_of(&lyrics) != *lock(&state.loaded_text)
}

fn may_close(app: &AppHandle, state: &AppState) -> AppResult<bool> {
    if loses_unsynced_text(app, state) {
        let texts = texts(app);
        let close = message_dialog(app, texts.unsynced_message)
            .title(texts.unsynced_title)
            .kind(MessageDialogKind::Warning)
            .buttons(MessageDialogButtons::OkCancelCustom(
                texts.close,
                texts.cancel,
            ))
            .blocking_show();
        return Ok(close);
    }
    may_lose_changes(app, state)
}

fn may_lose_changes(app: &AppHandle, state: &AppState) -> AppResult<bool> {
    if !has_unsaved_changes(state) {
        return Ok(true);
    }
    let texts = texts(app);
    let answer = message_dialog(app, texts.unsaved_message)
        .title(texts.unsaved_title)
        .buttons(MessageDialogButtons::YesNoCancelCustom(
            texts.save.clone(),
            texts.dont_save.clone(),
            texts.cancel,
        ))
        .blocking_show_with_result();
    // The dialog answers with the label of the clicked button
    match answer {
        MessageDialogResult::Custom(label) if label == texts.save => {
            let saved = save(app, state)?;
            Ok(saved.is_some())
        }
        MessageDialogResult::Custom(label) => Ok(label == texts.dont_save),
        _ => Ok(false),
    }
}

fn main() -> ExitCode {
    crash_log::log_panics();
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            if let Some(window) = app.get_webview_window("main")
                && let Err(error) = window.unminimize().and_then(|()| window.set_focus())
            {
                log::error!("Could not show the open window: {error}");
            }
        }))
        .plugin(crash_log::plugin())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_window_state::Builder::new()
                .with_state_flags(StateFlags::all() - StateFlags::DECORATIONS - StateFlags::VISIBLE)
                .build(),
        )
        .on_window_event(|window, event| match event {
            WindowEvent::CloseRequested { api, .. }
                if has_unsaved_changes(&window.state::<AppState>())
                    || loses_unsynced_text(window.app_handle(), &window.state::<AppState>()) =>
            {
                api.prevent_close();
                let window = window.clone();
                std::thread::spawn(move || {
                    match may_close(window.app_handle(), &window.state::<AppState>()) {
                        Ok(true) => {
                            if let Err(error) = window.destroy() {
                                log::error!("Could not close the window: {error}");
                            }
                        }
                        Ok(false) => {}
                        Err(error) => {
                            if let Err(error) = window.emit("save-failed", &error) {
                                log::error!("Could not report a failed save: {error}");
                            }
                        }
                    }
                });
            }
            WindowEvent::Destroyed => {
                if let Err(error) = save_session(window.app_handle(), &window.state::<AppState>()) {
                    log::error!("Could not save the session: {error:?}");
                }
                crash_log::closed(window.app_handle());
            }
            _ => {}
        })
        .setup(|app| {
            *lock(&app.state::<AppState>().crash_log) = crash_log::start(app.handle());
            #[cfg(target_os = "linux")]
            realtime::leave_time_to_slow_down();
            let title_bar = current_settings(app.handle()).title_bar;
            if let Some(config) = app.config().app.windows.first() {
                WebviewWindowBuilder::from_config(app.handle(), config)?
                    .decorations(title_bar == TitleBar::System)
                    .build()?;
            }
            Ok(())
        })
        .manage(AppState {
            audio: Mutex::new(None),
            lyrics: Mutex::new(Lyrics::default()),
            history: Mutex::new(History::default()),
            lrc_path: Mutex::new(None),
            saved_lrc: Mutex::new(String::new()),
            loaded_text: Mutex::new(String::new()),
            cover: Mutex::new(None),
            song_details: Mutex::new(Details::default()),
            song_length: Mutex::new(None),
            volume: Mutex::new(DEFAULT_VOLUME),
            texts: Mutex::new(Texts::default()),
            crash_log: Mutex::new(None),
            folder: Mutex::new(None),
        })
        .invoke_handler(tauri::generate_handler![
            check_update,
            search_lrclib,
            use_found_lyrics,
            load_settings,
            save_settings,
            reset_settings,
            open_audio,
            close_audio,
            cover,
            open_folder,
            open_link,
            open_folder_song,
            open_lyrics,
            reopen_last_song,
            scan_folder,
            keep_session,
            last_crash,
            preview_lrc_header,
            toggle_pause,
            set_volume,
            set_speed,
            seek_step,
            position,
            stamp,
            save_lrc,
            unstamp,
            move_next,
            set_next,
            edit_line,
            insert_line,
            delete_line,
            split_line,
            join_with_next,
            nudge,
            shift_from,
            set_time,
            clear_lyrics,
            remove_empty_lines,
            set_text,
            remove_section_labels,
            brackets_to_parentheses,
            set_details,
            waveform,
            seek_to,
            checkpoint,
            undo,
            redo,
            set_texts,
        ]);

    match builder.run(tauri::generate_context!()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("LiSync could not start: {error}");
            ExitCode::FAILURE
        }
    }
}
