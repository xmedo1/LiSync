import { invoke } from "@tauri-apps/api/core";

export type Line = { text: string; time: string | null; seconds: number | null };
export type Lyrics = { lines: Line[]; next: number };
type Position = { time: string; seconds: number; line: number | null; paused: boolean; finished: boolean };
export type Tab = "text" | "sync";
type Song = { name: string; length: string | null };

export const app = $state({
  tab: "sync" as Tab,
  song: "",
  length: null as string | null,
  lyrics: { lines: [], next: 0 } as Lyrics,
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
    app.saved = "";
    loadWaveform(song.name);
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
    app.lyrics = loaded;
    app.selected = null;
  }
}

export async function sync(command: "stamp" | "unstamp") {
  const updated = await call<Lyrics>(command);
  if (updated) {
    app.lyrics = updated;
  }
}

export async function moveNext(forward: boolean) {
  const updated = await call<Lyrics>("move_next", { forward });
  if (updated) {
    app.lyrics = updated;
  }
}

export async function nudge(later: boolean) {
  if (app.selected === null) {
    return;
  }
  const updated = await call<Lyrics>("nudge", { index: app.selected, later });
  if (updated) {
    app.lyrics = updated;
  }
}

export async function setTime(index: number, seconds: number) {
  const updated = await call<Lyrics>("set_time", { index, seconds });
  if (updated) {
    app.lyrics = updated;
  }
}

export async function save() {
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