<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let song = $state("");
  let error = $state("");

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
</script>

<main>
  <h1>LiSync</h1>
  <button onclick={openSong}>Open song</button>

  {#if song}
    <p>{song}</p>
    <button onclick={() => call("seek_step", { forward: false })}>-5 s</button>
    <button onclick={() => call("toggle_pause")}>Play / Pause</button>
    <button onclick={() => call("seek_step", { forward: true })}>+5 s</button>
  {/if}

  {#if error}
    <p>{error}</p>
  {/if}
</main>