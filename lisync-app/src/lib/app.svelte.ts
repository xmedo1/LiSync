import { invoke } from "@tauri-apps/api/core";

export type Line = { text: string; time: string | null };
export type Lyrics = { lines: Line[]; next: number };

export const app = $state({
  song: "",
  lyrics: { lines: [], next: 0 } as Lyrics,
  position: "00:00.00",
  saved: "",
  error: "",
});

export async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
  try {
    app.error = "";
    return await invoke<T>(command, args);
  } catch (e) {
    app.error = String(e);
  }
}

export async function openSong() {
  const name = await call<string | null>("open_audio");
  if (name) {
    app.song = name;
    app.saved = "";
  }
}

export async function openLyrics() {
  const loaded = await call<Lyrics | null>("open_lyrics");
  if (loaded) {
    app.lyrics = loaded;
  }
}

export async function sync(command: "stamp" | "unstamp") {
  const updated = await call<Lyrics>(command);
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
  app.position = await invoke<string>("position");
}