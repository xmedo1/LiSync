<script lang="ts">
  import { app, openLyrics, openSong, save } from "#lib/app.svelte.js";
</script>

<header>
  <span class="song" class:empty={!app.song}>{app.song || "No song open"}</span>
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

  .empty {
    color: var(--muted);
    font-weight: normal;
  }
</style>