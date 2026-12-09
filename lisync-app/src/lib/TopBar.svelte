<script lang="ts">
  import { Redo2, Settings, Undo2 } from "@lucide/svelte";
  import SettingsDialog from "#lib/SettingsDialog.svelte";
  import SongCard from "#lib/SongCard.svelte";
  import WindowControls from "#lib/WindowControls.svelte";
  import { app, openLyrics, openSong, redo, save, undo } from "#lib/app.svelte.js";

  let settingsDialog: SettingsDialog | undefined = $state();
</script>

<header data-tauri-drag-region="deep">
  <SongCard />
  <button class="icon" onclick={undo} aria-label="Undo" title="Undo (Ctrl + Z)">
    <Undo2 />
  </button>
  <button class="icon" onclick={redo} aria-label="Redo" title="Redo (Ctrl + Y)">
    <Redo2 />
  </button>
  <button
    class="icon"
    onclick={() => settingsDialog?.open()}
    aria-label="Settings"
    title="Settings"
  >
    <Settings />
  </button>
  <button onclick={openSong}>Open song</button>
  <button onclick={openLyrics}>Open lyrics</button>
  <button class="primary" onclick={save} disabled={!app.song}>Save LRC</button>
  {#if !app.systemFrame}
    <WindowControls />
  {/if}
</header>

<SettingsDialog bind:this={settingsDialog} />

<style>
  header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.6rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
    user-select: none;
  }

  .icon {
    display: grid;
    place-items: center;
    padding: 0.4rem;
  }

  .icon :global(svg) {
    width: 1.1rem;
    height: 1.1rem;
  }

</style>