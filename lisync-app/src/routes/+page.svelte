<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type Line = { text: string; time: string | null };
  type Lyrics = { lines: Line[]; next: number };

  let song = $state("");
  let lyrics = $state<Lyrics>({ lines: [], next: 0 });
  let error = $state("");
  let position = $state("00:00.00");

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
    }
  }

  async function openLyrics() {
    const loaded = await call<Lyrics | null>("open_lyrics");
    if (loaded) {
      lyrics = loaded;
    }
  }
</script>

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
  {/if}

  {#if error}
    <p>{error}</p>
  {/if}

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