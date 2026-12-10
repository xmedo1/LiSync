import { invoke } from "@tauri-apps/api/core";

export type Line = { text: string; time: string | null; seconds: number | null };
export type Details = { title: string; artist: string; album: string; lyricist: string; syncedBy: string };
export type Lyrics = { lines: Line[]; next: number; details: Details; canUndo: boolean; canRedo: boolean };
type Position = { time: string; seconds: number; line: number | null; paused: boolean; finished: boolean };
export type Tab = "text" | "sync" | "preview";
export type Theme = "system" | "light" | "dark";
export type Accent = "green" | "blue" | "violet" | "orange" | "rose";
export type TitleBar = "custom" | "system";
// Must match `Settings` in lisync-core/src/settings.rs
export type Settings = {
  theme: Theme;
  accent: Accent;
  titleBar: TitleBar;
  volume: number;
  speed: number;
};
export const SPEEDS = [0.5, 0.75, 1, 1.25, 1.5, 2];

type Song = {
  name: string;
  length: string | null;
  title: string | null;
  artist: string | null;
  cover_type: string | null;
  lyrics: Lyrics;
};

export const app = $state({
  tab: "text" as Tab,
  systemFrame: false,
  song: "",
  length: null as string | null,
  title: null as string | null,
  artist: null as string | null,
  cover: "",
  lyrics: {
    lines: [],
    next: 0,
    details: { title: "", artist: "", album: "", lyricist: "", syncedBy: "" },
    canUndo: false,
    canRedo: false,
  } as Lyrics,
  text: "",
  position: "00:00.00",
  seconds: 0,
  current: null as number | null,
  paused: false,
  finished: false,
  selected: null as number | null,
  saved: "",
  error: "",
});

class Waveform {
  peaks = $state.raw<number[]>([]);
}

export const waveform = new Waveform();

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  try {
    app.error = "";
    return await invoke<T>(command, args);
  } catch (e) {
    app.error = String(e);
  }
}

export async function openSong() {
  const song = await call<Song | null>("open_audio");
  if (song) {
    app.song = song.name;
    app.length = song.length;
    app.title = song.title;
    app.artist = song.artist;
    showLyrics(song.lyrics);
    app.saved = "";
    loadCover(song.cover_type);
    loadWaveform(song.name);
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

async function loadWaveform(song: string) {
  waveform.peaks = [];
  const peaks = await call<number[]>("waveform");
  if (peaks && app.song === song) {
    waveform.peaks = peaks;
  }
}

export async function openLyrics() {
  const loaded = await call<Lyrics | null>("open_lyrics");
  if (loaded) {
    showLyrics(loaded);
    app.selected = null;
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
  app.lyrics = lyrics;
  app.text = lyrics.lines.map((line) => line.text).join("\n");
}

export async function setText(text: string) {
  app.text = text;
  const updated = await call<Lyrics>("set_text", { text });
  if (updated) {
    app.lyrics = updated;
  }
}

export async function sync(command: "stamp" | "unstamp") {
  await changeLyrics(command);
}

export async function moveNext(forward: boolean) {
  await changeLyrics("move_next", { forward });
}

export async function nudge(later: boolean) {
  if (app.selected !== null) {
    await changeLyrics("nudge", { index: app.selected, later });
  }
}

export async function setTime(index: number, seconds: number) {
  await changeLyrics("set_time", { index, seconds });
}

export async function editLine(index: number, text: string) {
  await changeLyrics("edit_line", { index, text });
}

export async function insertLine(index: number, text: string) {
  if (await changeLyrics("insert_line", { index, text })) {
    app.selected = index;
  }
}

export async function deleteLine(index: number) {
  if (await changeLyrics("delete_line", { index })) {
    // Select the line that took its place, or the new last one
    const last = app.lyrics.lines.length - 1;
    app.selected = last < 0 ? null : Math.min(index, last);
  }
}

export async function clearLyrics() {
  if (await changeLyrics("clear_lyrics")) {
    app.selected = null;
  }
}

export async function splitLine(index: number, first: string, second: string) {
  if (await changeLyrics("split_line", { index, first, second })) {
    app.selected = index + 1;
  }
}

export async function mergeLine(index: number) {
  if (await changeLyrics("merge_line", { index })) {
    app.selected = index;
  }
}

export async function setDetails(details: Details) {
  await changeLyrics("set_details", details);
}

export const settings: Settings = $state({
  theme: "system",
  accent: "green",
  titleBar: "custom",
  volume: 1,
  speed: 1,
});

export async function loadSettings() {
  const loaded = await call<Settings>("load_settings");
  if (loaded) {
    Object.assign(settings, loaded);
  }
  setVolume(settings.volume);
  setSpeed(settings.speed);
}

export function setVolume(volume: number) {
  settings.volume = volume;
  call("set_volume", { volume });
}

export function setSpeed(speed: number) {
  settings.speed = speed;
  call("set_speed", { speed });
}

export async function saveSettings() {
  await call("save_settings", { settings });
}

export async function undo() {
  if (await changeLyrics("undo")) {
    keepSelection();
  }
}

export async function redo() {
  if (await changeLyrics("redo")) {
    keepSelection();
  }
}

function keepSelection() {
  const last = app.lyrics.lines.length - 1;
  if (app.selected !== null && app.selected > last) {
    app.selected = last < 0 ? null : last;
  }
}

export function canSave() {
  return app.song !== "" && app.lyrics.lines.some((line) => line.time !== null);
}

export async function save() {
  if (!canSave()) {
    return;
  }
  const path = await call<string | null>("save_lrc");
  if (path) {
    app.saved = `Saved ${path}`;
  }
}

export async function updatePosition() {
  const position = await invoke<Position>("position");
  app.position = position.time;
  app.seconds = position.seconds;
  app.current = position.line;
  app.paused = position.paused;
  app.finished = position.finished;
}