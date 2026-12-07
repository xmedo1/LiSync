<script lang="ts">
  import { Redo2, Undo2 } from "@lucide/svelte";
  import { app, openLyrics, openSong, redo, save, undo } from "#lib/app.svelte.js";
</script>

<header>
  <span class="song" class:empty={!app.song}>{app.song || "No song open"}</span>
  <button class="icon" onclick={undo} aria-label="Undo" title="Undo (Ctrl + Z)">
    <Undo2 />
  </button>
  <button class="icon" onclick={redo} aria-label="Redo" title="Redo (Ctrl + Y)">
    <Redo2 />
  </button>
  <button onclick={openSong}>Open song</button>
  <button onclick={openLyrics}>Open lyrics</button>
  <button class="primary" onclick={save} disabled={!app.song}>Save LRC</button>
</header>

<style>
  header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.6rem 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }

  .song {
    flex: 1;
    overflow: hidden;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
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

  .empty {
    color: var(--muted);
    font-weight: normal;
  }
</style>