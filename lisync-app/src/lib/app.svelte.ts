import { invoke } from "@tauri-apps/api/core";
import { LogicalSize } from "@tauri-apps/api/dpi";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { Image } from "@tauri-apps/api/image";
import { getCurrentWindow } from "@tauri-apps/api/window";
import icon from "../../app-icon.svg?raw";
import { describeDamagedSettings, describeError } from "#lib/errors.js";
import { dialogTexts, formatNumber, setLanguage, t } from "#lib/i18n/index.svelte.js";
import { keysText, withKeys } from "#lib/shortcuts.js";

export type Line = { text: string; time: string | null; seconds: number | null; edited: boolean };
export type Details = {
  title: string;
  artist: string;
  album: string;
  lyricist: string;
  syncedBy: string;
};
export type Lyrics = {
  lines: Line[];
  next: number;
  details: Details;
  canUndo: boolean;
  canRedo: boolean;
  labelLines: number;
  bracketLines: number;
};
type Position = {
  time: string;
  seconds: number;
  line: number | null;
  paused: boolean;
  finished: boolean;
};
export type Tab = "text" | "sync" | "preview";
export type Theme = "system" | "light" | "dark";
export type Accent = "green" | "blue" | "violet" | "orange" | "rose";
export type TitleBar = "custom" | "system";
export type TextSize = "small" | "normal" | "large";
export type WaveformLook = "bars" | "peaks" | "smooth";
export type SettingsSection = "general" | "appearance" | "lrc" | "sync" | "shortcuts" | "about";
export type SaveLocation = "nextToSong" | "askEveryTime";
export type HeaderTags = {
  enabled: boolean;
  artist: boolean;
  title: boolean;
  album: boolean;
  lyricist: boolean;
  syncedBy: boolean;
  length: boolean;
  program: boolean;
};
// Must match `Settings` in lisync-core/src/settings.rs
export type Settings = {
  language: string;
  rememberVolume: boolean;
  reopenLastSong: boolean;
  checkForUpdates: boolean;
  theme: Theme;
  accent: Accent;
  titleBar: TitleBar;
  textSize: TextSize;
  waveform: WaveformLook;
  volume: number;
  headerTags: HeaderTags;
  syncedBy: string;
  artists: { separators: string[]; joinWith: string };
  saveLocation: SaveLocation;
  askBeforeReplacing: boolean;
  sync: { reactionMs: number; seekMs: number; nudgeMs: number; emptyLinesAreBreaks: boolean };
  shortcuts: Record<string, string>;
};
export const SPEEDS = [0.5, 0.75, 1, 1.25, 1.5, 2];

export type FileInfo = {
  format: string;
  size: number | null;
  bitrateKbps: number | null;
  sampleRateHz: number | null;
  bitDepth: number | null;
  channels: number | null;
};

type Song = {
  path: string;
  name: string;
  length: string | null;
  title: string | null;
  artist: string | null;
  cover_type: string | null;
  file: FileInfo;
  lyrics: Lyrics;
};

export type SongStatus =
  { kind: "noLyrics" } | { kind: "partly"; synced: number; total: number } | { kind: "done" };
export type FolderSong = {
  path: string;
  name: string;
  status: SongStatus;
  lrc: boolean;
  txt: boolean;
};
export type Folder = {
  path: string;
  name: string;
  folders: Folder[];
  songs: FolderSong[];
  done: number;
  total: number;
};

export const app = $state({
  tab: "text" as Tab,
  systemFrame: false,
  song: "",
  songPath: "",
  folderOpen: false,
  length: null as string | null,
  file: null as FileInfo | null,
  title: null as string | null,
  artist: null as string | null,
  cover: "",
  lyrics: {
    lines: [],
    next: 0,
    details: { title: "", artist: "", album: "", lyricist: "", syncedBy: "" },
    canUndo: false,
    canRedo: false,
    labelLines: 0,
    bracketLines: 0,
  } as Lyrics,
  text: "",
  position: "00:00.00",
  seconds: 0,
  current: null as number | null,
  editing: null as number | null,
  paused: true,
  finished: false,
  speed: 1,
  shortcutsOpen: false,
  lrclibOpen: false,
  settingsOpen: false,
  settingsSection: "general" as SettingsSection,
  message: "",
  messageAction: null as { text: string; label: string; run: () => void } | null,
  error: "",
});

class Waveform {
  peaks = $state.raw<[number, number][]>([]);
  loading = $state(false);
}

export const waveform = new Waveform();

class Library {
  folder = $state.raw<Folder | null>(null);
}

export const library = new Library();

export async function call<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T | undefined> {
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    app.error = describeError(error);
  }
}

function showMessage(text: string, action?: { label: string; run: () => void }) {
  app.error = "";
  app.message = text;
  app.messageAction = action ? { text, ...action } : null;
}

export async function openSong(path?: string, offerLrc = true) {
  const breaks = settings.sync.emptyLinesAreBreaks;
  const song = await call<Song | null>("open_audio", { path, breaks, offerLrc });
  if (song) {
    showSong(song);
  }
}

function showSong(song: Song) {
  app.songPath = song.path;
  app.song = song.name;
  app.length = song.length;
  app.file = song.file;
  app.title = song.title;
  app.artist = song.artist;
  app.speed = 1;
  showLyrics(song.lyrics);
  app.message = "";
  void loadCover(song.cover_type);
  void loadWaveform();
}

export async function closeSong() {
  const lyrics = await call<Lyrics>("close_audio");
  if (lyrics) {
    showLyrics(lyrics);
  }
  app.song = "";
  app.songPath = "";
  app.length = null;
  app.file = null;
  app.title = null;
  app.artist = null;
  app.speed = 1;
  URL.revokeObjectURL(app.cover);
  app.cover = "";
  waveformRequest += 1;
  waveform.peaks = [];
  waveform.loading = false;
}

type Session = { song: Song | null; songError: unknown; lyrics: Lyrics };

async function reopenLastSong() {
  const session = await call<Session | null>("reopen_last_song", {
    breaks: settings.sync.emptyLinesAreBreaks,
  });
  if (session) {
    if (session.song) {
      showSong(session.song);
    }
    showLyrics(session.lyrics);
    if (session.songError) {
      app.error = describeError(session.songError);
    }
  }
}

export async function openFolder(path?: string): Promise<boolean> {
  const folder = await call<Folder | null>("open_folder", { path });
  if (folder) {
    library.folder = folder;
    app.folderOpen = true;
  }
  return folder !== null;
}

export async function scanFolder() {
  const folder = await call<Folder | null>("scan_folder");
  if (folder !== undefined) {
    library.folder = folder;
  }
}

export async function openFolderSong(path: string) {
  const breaks = settings.sync.emptyLinesAreBreaks;
  const song = await call<Song | null>("open_folder_song", { path, breaks });
  if (song) {
    showSong(song);
    app.folderOpen = false;
  }
}

export function toggleFolder() {
  app.folderOpen = !app.folderOpen;
  if (app.folderOpen) {
    void scanFolder();
  }
}

async function loadCover(type: string | null) {
  URL.revokeObjectURL(app.cover);
  app.cover = "";
  if (type === null) {
    return;
  }
  const bytes = await call<ArrayBuffer>("cover");
  if (bytes) {
    app.cover = URL.createObjectURL(new Blob([bytes], { type }));
  }
}

let waveformRequest = 0;

async function loadWaveform() {
  waveformRequest += 1;
  const request = waveformRequest;
  waveform.peaks = [];
  waveform.loading = true;
  const peaks = await call<[number, number][]>("waveform");
  if (request === waveformRequest) {
    waveform.loading = false;
    if (peaks) {
      waveform.peaks = peaks;
    }
  }
}

export async function openLyrics(path?: string) {
  const breaks = settings.sync.emptyLinesAreBreaks;
  const loaded = await call<Lyrics | null>("open_lyrics", { path, breaks });
  if (loaded) {
    showLyrics(loaded);
  }
}

// Must match AUDIO_EXTENSIONS in src-tauri/src/main.rs
const AUDIO_EXTENSIONS = ["mp3", "flac", "ogg", "wav", "m4a"];
const LYRICS_EXTENSIONS = ["txt", "lrc"];

export async function openDropped(paths: string[]) {
  const extension = (path: string) => path.split(".").pop()?.toLowerCase() ?? "";
  const song = paths.find((path) => AUDIO_EXTENSIONS.includes(extension(path)));
  const lyrics = paths.find((path) => LYRICS_EXTENSIONS.includes(extension(path)));
  if (!song && !lyrics) {
    if (paths.length !== 1 || !(await openFolder(paths[0]))) {
      app.error = t("wrongDrop");
    }
    return;
  }
  if (song) {
    await openSong(song, !lyrics);
  }
  if (lyrics) {
    await openLyrics(lyrics);
  }
}

async function changeLyrics(command: string, args?: Record<string, unknown>): Promise<boolean> {
  const updated = await call<Lyrics>(command, args);
  if (!updated) {
    return false;
  }
  showLyrics(updated);
  return true;
}

function showLyrics(lyrics: Lyrics) {
  const sameLines =
    lyrics.lines.length === app.lyrics.lines.length &&
    lyrics.lines.every((line, index) => line.text === app.lyrics.lines[index].text);
  app.lyrics = lyrics;
  if (!sameLines) {
    app.text = lyrics.lines.map((line) => line.text).join("\n");
  }
}

export async function setText(text: string) {
  app.text = text;
  const breaks = settings.sync.emptyLinesAreBreaks;
  const updated = await call<Lyrics>("set_text", { text, breaks });
  if (updated) {
    app.lyrics = updated;
  }
}

async function fixBrackets(command: string) {
  const breaks = settings.sync.emptyLinesAreBreaks;
  const fixed = await call<{ text: string; lyrics: Lyrics }>(command, { text: app.text, breaks });
  if (fixed) {
    app.text = fixed.text;
    app.lyrics = fixed.lyrics;
  }
}

export async function removeSectionLabels() {
  await fixBrackets("remove_section_labels");
}

export async function bracketsToParentheses() {
  await fixBrackets("brackets_to_parentheses");
}

export async function stamp() {
  await changeLyrics("stamp", { reactionMs: settings.sync.reactionMs });
}

export async function unstamp() {
  await changeLyrics("unstamp");
}

export function seekStep(forward: boolean) {
  void call("seek_step", { forward, stepMs: settings.sync.seekMs });
}

export async function moveNext(forward: boolean) {
  await changeLyrics("move_next", { forward });
}

export async function setNext(index: number) {
  await changeLyrics("set_next", { index });
}

export function nudgeTarget(): number | null {
  for (const index of [app.lyrics.next, app.lyrics.next - 1]) {
    if (app.lyrics.lines[index]?.time != null) {
      return index;
    }
  }
  return null;
}

export async function nudge(later: boolean) {
  const index = nudgeTarget();
  if (index !== null) {
    await changeLyrics("nudge", { index, later, stepMs: settings.sync.nudgeMs });
  }
}

export async function shiftFrom(later: boolean) {
  const index = nudgeTarget();
  if (index !== null) {
    await changeLyrics("shift_from", { index, later, stepMs: settings.sync.nudgeMs });
  }
}

let editingNewLine = false;

export function startEditing(index = app.lyrics.next) {
  if (index < app.lyrics.lines.length) {
    app.editing = index;
    editingNewLine = false;
  }
}

export async function finishEditing(text: string) {
  const index = app.editing;
  if (index === null) {
    return;
  }
  if (editingNewLine && text.trim() === "" && !settings.sync.emptyLinesAreBreaks) {
    await cancelEditing();
    return;
  }
  app.editing = null;
  editingNewLine = false;
  if (text.trim() !== app.lyrics.lines[index].text) {
    await changeLyrics("edit_line", { index, text });
  }
}

export async function cancelEditing() {
  app.editing = null;
  if (editingNewLine) {
    editingNewLine = false;
    await undo();
  }
}

export async function insertLine() {
  const index = Math.min(app.lyrics.next + 1, app.lyrics.lines.length);
  if (await changeLyrics("insert_line", { index })) {
    startEditing(app.lyrics.next);
    editingNewLine = true;
  }
}

export async function splitEditedLine() {
  const editor = document.getElementById("line-editor");
  const index = app.editing;
  if (!(editor instanceof HTMLInputElement) || index === null) {
    return;
  }
  const cursor = editor.selectionStart ?? editor.value.length;
  app.editing = null;
  editingNewLine = false;
  const first = editor.value.slice(0, cursor);
  const second = editor.value.slice(cursor);
  await changeLyrics("split_line", { index, first, second });
}

export async function joinWithNext() {
  const index = app.lyrics.next;
  if (index + 1 < app.lyrics.lines.length) {
    await changeLyrics("join_with_next", { index });
  }
}

export async function deleteLine() {
  const index = app.lyrics.next;
  if (index < app.lyrics.lines.length) {
    await changeLyrics("delete_line", { index });
  }
}

export async function setTime(index: number, seconds: number) {
  await changeLyrics("set_time", { index, seconds });
}

export async function clearLyrics() {
  if (await changeLyrics("clear_lyrics")) {
    showMessage(t("lyricsCleared", { undo: withKeys(t("undo"), "undo") }));
  }
}

export async function removeEmptyLines() {
  await changeLyrics("remove_empty_lines");
}

export async function setDetails(details: Details) {
  app.lyrics.details = details;
  const updated = await call<Lyrics>("set_details", details);
  if (updated) {
    updated.details = app.lyrics.details;
    app.lyrics = updated;
  }
}

export const settings: Settings = $state({
  language: "system",
  rememberVolume: true,
  reopenLastSong: false,
  checkForUpdates: true,
  theme: "system",
  accent: "green",
  titleBar: "custom",
  textSize: "normal",
  waveform: "bars",
  volume: 0.5,
  headerTags: {
    enabled: true,
    artist: true,
    title: true,
    album: true,
    lyricist: true,
    syncedBy: true,
    length: true,
    program: false,
  },
  syncedBy: "",
  artists: { separators: ["\\", ";"], joinWith: ", " },
  saveLocation: "nextToSong",
  askBeforeReplacing: true,
  sync: { reactionMs: 0, seekMs: 5000, nudgeMs: 100, emptyLinesAreBreaks: true },
  shortcuts: {},
});

export async function loadSettings() {
  const loaded = await call<{ settings: Settings; damaged: boolean; damagedCopy: string | null }>(
    "load_settings",
  );
  if (loaded) {
    Object.assign(settings, loaded.settings);
  }
  applyLanguage();
  setVolume(settings.volume);
  if (settings.reopenLastSong) {
    await reopenLastSong();
    void scanFolder();
  }
  const crashLog = await call<string | null>("last_crash");
  if (crashLog && !app.error) {
    app.message = t("lastRunCrashed", { path: crashLog });
  }
  if (loaded?.damaged) {
    app.error = describeDamagedSettings(loaded.damagedCopy);
  }
  void checkUpdateAtStart();
}

// Must match `Release` in src-tauri/src/online.rs
export type Release = { version: string; url: string };

async function checkUpdateAtStart() {
  if (!settings.checkForUpdates) {
    return;
  }
  try {
    const release = await invoke<Release | null>("check_update");
    if (release && !app.message && !app.error) {
      showMessage(t("updateAvailable", { version: release.version }), {
        label: t("download"),
        run: () => openLink("releases"),
      });
    }
  } catch {
    // Offline or GitHub is down; the next start tries again
  }
}

export async function checkUpdateNow(): Promise<Release | null> {
  try {
    return await invoke<Release | null>("check_update");
  } catch (error) {
    throw new Error(describeError(error), { cause: error });
  }
}

export function openLink(link: "repository" | "releases") {
  void call("open_link", { link });
}

// Must match `Found` in lisync-core/src/lrclib.rs
export type Found = {
  id: number;
  title: string;
  artist: string;
  album: string;
  seconds: number | null;
  difference: number | null;
  sameLength: boolean;
  instrumental: boolean;
  plain: string | null;
  synced: string | null;
};

export async function searchLrclib(title: string, artist: string): Promise<Found[]> {
  try {
    return await invoke<Found[]>("search_lrclib", { title, artist });
  } catch (error) {
    throw new Error(describeError(error), { cause: error });
  }
}

export async function useFoundLyrics(text: string, synced: boolean) {
  const breaks = settings.sync.emptyLinesAreBreaks;
  if (await changeLyrics("use_found_lyrics", { text, synced, breaks })) {
    app.lrclibOpen = false;
  }
}

export function setVolume(volume: number) {
  settings.volume = volume;
  void call("set_volume", { volume });
}

let volumeBeforeMute = 0.5;

export function toggleMute() {
  if (settings.volume > 0) {
    volumeBeforeMute = settings.volume;
    setVolume(0);
  } else {
    setVolume(volumeBeforeMute);
  }
  void saveSettings();
}

export function setSpeed(speed: number) {
  app.speed = speed;
  void call("set_speed", { speed });
}

export function changeSpeed(faster: boolean) {
  const speed = faster
    ? SPEEDS.find((speed) => speed > app.speed)
    : SPEEDS.findLast((speed) => speed < app.speed);
  if (speed !== undefined) {
    setSpeed(speed);
  }
}

const TEXT_SIZES: TextSize[] = ["small", "normal", "large"];
const ZOOM: Record<TextSize, number> = { small: 0.9, normal: 1, large: 1.15 };
// Must match the window's minWidth and minHeight in tauri.conf.json
const MIN_WIDTH = 900;
const MIN_HEIGHT = 560;

// Scales the whole window like browser zoom, and its smallest size with it, so everything still fits
export async function applyTextSize(size: TextSize) {
  const zoom = ZOOM[size];
  try {
    await getCurrentWebview().setZoom(zoom);
    await getCurrentWindow().setMinSize(new LogicalSize(MIN_WIDTH * zoom, MIN_HEIGHT * zoom));
  } catch (error) {
    app.error = describeError(error);
  }
}

const ICON_SIZE = 256;
export async function applyAccentIcon() {
  const style = getComputedStyle(document.documentElement);
  const color = (name: string) => style.getPropertyValue(name).trim();
  const svg = icon
    .replaceAll("#34d399", color("--logo-light"))
    .replaceAll("#047857", color("--logo-dark"))
    .replaceAll("#064e3b", color("--logo-ink"));
  const url = URL.createObjectURL(new Blob([svg], { type: "image/svg+xml" }));
  try {
    const picture = new window.Image(ICON_SIZE, ICON_SIZE);
    picture.src = url;
    await picture.decode();
    const canvas = document.createElement("canvas");
    canvas.width = ICON_SIZE;
    canvas.height = ICON_SIZE;
    const context = canvas.getContext("2d");
    if (!context) {
      return;
    }
    context.drawImage(picture, 0, 0, ICON_SIZE, ICON_SIZE);
    const pixels = context.getImageData(0, 0, ICON_SIZE, ICON_SIZE).data;
    await getCurrentWindow().setIcon(await Image.new(pixels.buffer, ICON_SIZE, ICON_SIZE));
  } catch {
    // Only the icon's color is lost, not worth a message
  } finally {
    URL.revokeObjectURL(url);
  }
}

export function setTextSize(size: TextSize) {
  settings.textSize = size;
  void saveSettings();
}

// One size bigger or smaller, stopping at both ends
export function stepTextSize(bigger: boolean) {
  const index = TEXT_SIZES.indexOf(settings.textSize) + (bigger ? 1 : -1);
  const size = TEXT_SIZES[index];
  if (size !== undefined) {
    setTextSize(size);
  }
}

export async function saveSettings() {
  await call("save_settings", { settings });
}

export async function previewLrcHeader(tags: HeaderTags, sample: Details) {
  return await call<string>("preview_lrc_header", { tags, sample });
}

export async function setBreaks(breaks: boolean) {
  settings.sync.emptyLinesAreBreaks = breaks;
  await saveSettings();
  if (app.text.trim() !== "") {
    await setText(app.text);
  }
}

export function formatStep(ms: number) {
  return `${formatNumber(ms / 1000)} s`;
}

export function openSettings(section: SettingsSection = "general") {
  app.settingsSection = section;
  app.settingsOpen = true;
}

export async function resetSettings() {
  const defaults = await call<Settings>("reset_settings");
  if (defaults) {
    Object.assign(settings, defaults);
    applyLanguage();
    setVolume(settings.volume);
  }
}

export function applyLanguage() {
  setLanguage(settings.language);
  void call("set_texts", { texts: dialogTexts() });
}

export async function undo() {
  await changeLyrics("undo");
}

export async function redo() {
  await changeLyrics("redo");
}

export function outOfOrder(lines: Line[]): boolean[] {
  const marks: boolean[] = [];
  let previous: number | null = null;
  for (const line of lines) {
    marks.push(line.seconds !== null && previous !== null && line.seconds < previous);
    if (line.seconds !== null) {
      previous = line.seconds;
    }
  }
  return marks;
}

export function canSave() {
  return app.song !== "" && app.lyrics.lines.some((line) => line.time !== null);
}

export async function save() {
  if (!canSave()) {
    return;
  }
  const path = await call<string | null>("save_lrc");
  if (path && library.folder) {
    showMessage(t("savedNextSong", { path, keys: keysText("folder") }));
    void scanFolder();
  } else if (path) {
    showMessage(t("saved", { path }));
  }
}

let playingLine: { from: number; to: number; afterPoll: number } | null = null;
let polls = 0;

export async function updatePosition() {
  polls += 1;
  const poll = polls;
  const position = await invoke<Position>("position");
  app.position = position.time;
  app.seconds = position.seconds;
  app.current = position.line;
  app.paused = position.paused;
  app.finished = position.finished;

  if (playingLine === null || poll <= playingLine.afterPoll) {
    return;
  }
  const outside = position.seconds < playingLine.from - 0.5 || position.seconds >= playingLine.to;
  if (position.paused || outside) {
    const reachedTheEnd = !position.paused && position.seconds >= playingLine.to;
    playingLine = null;
    if (reachedTheEnd) {
      await call("toggle_pause");
    }
  }
}

export async function playLine() {
  const index = nudgeTarget();
  if (index === null) {
    return;
  }
  const from = app.lyrics.lines[index].seconds ?? 0;
  const next = app.lyrics.lines.slice(index + 1).find((line) => (line.seconds ?? -1) > from);
  playingLine = null;
  await call("seek_to", { seconds: from });
  if (app.paused) {
    await call("toggle_pause");
  }
  if (next?.seconds != null) {
    playingLine = { from, to: next.seconds, afterPoll: polls };
  }
}
