<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type Line = { text: string; time: string | null };
  type Lyrics = { lines: Line[]; next: number };

  let song = $state("");
  let lyrics = $state<Lyrics>({ lines: [], next: 0 });
  let error = $state("");
  let position = $state("00:00.00");
  let saved = $state("");

  $effect(() => {
    const timer = setInterval(async () => {
      position = await invoke<string>("position");
    }, 100);
    return () => clearInterval(timer);
  });

  async function call<T>(command: string, args?: Record<string, unknown>): Promise<T | undefined> {
    try {
      error = "";
      return await invoke<T>(command, args);
    } catch (e) {
      error = String(e);
    }
  }

  async function openSong() {
    const name = await call<string | null>("open_audio");
    if (name) {
      song = name;
      saved = "";
    }
  }

  async function sync(command: string) {
    const updated = await call<Lyrics>(command);
    if (updated) {
      lyrics = updated;
    }
  }

  async function save() {
    const path = await call<string | null>("save_lrc");
    if (path) {
      saved = `Saved ${path}`;
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if (event.repeat) {
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      sync("stamp");
    } else if (event.key === "Backspace") {
      event.preventDefault();
      sync("unstamp");
    } else if (event.key === "s" && event.ctrlKey) {
      event.preventDefault();
      save();
    }
  }

  async function openLyrics() {
    const loaded = await call<Lyrics | null>("open_lyrics");
    if (loaded) {
      lyrics = loaded;
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<main>
  <h1>LiSync</h1>
  <button onclick={openSong}>Open song</button>
  <button onclick={openLyrics}>Open lyrics</button>

  {#if song}
    <p>{song}</p>
    <p>{position}</p>
    <button onclick={() => call("seek_step", { forward: false })}>-5 s</button>
    <button onclick={() => call("toggle_pause")}>Play / Pause</button>
    <button onclick={() => call("seek_step", { forward: true })}>+5 s</button>
    <button onclick={save}>Save LRC</button>
  {/if}

  {#if saved}
    <p>{saved}</p>
  {/if}

  {#if error}
    <p>{error}</p>
  {/if}

  <p>Enter: set the time of the bold line | Backspace: take the last time back | Ctrl+S: save</p>
  <ol>
    {#each lyrics.lines as line, index}
      <li class:next={index === lyrics.next}>
        {line.time ?? "--:--.--"}
        {line.text}
      </li>
    {/each}
  </ol>
</main>

<style>
  .next {
    font-weight: bold;
  }
</style>