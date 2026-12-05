<script lang="ts">
  import { app, call, nudge, openLyrics, openSong, save } from "#lib/app.svelte.js";
</script>

<div class="row">
  <button onclick={openSong}>Open song</button>
  <button onclick={openLyrics}>Open lyrics</button>
  {#if app.song}
    <span class="song">{app.song}</span>
  {/if}
</div>

{#if app.song}
  <div class="row">
    <span class="position">{app.finished ? "Finished" : app.position}</span>
    <button onclick={() => call("seek_step", { forward: false })}>-5 s</button>
    <button onclick={() => call("toggle_pause")}>Play / Pause</button>
    <button onclick={() => call("seek_step", { forward: true })}>+5 s</button>
    <button onclick={save}>Save LRC</button>
  </div>
{/if}

{#if app.selected !== null}
  <div class="row">
    <span>Line {app.selected + 1}</span>
    <button onclick={() => nudge(false)}>-0.1 s</button>
    <button onclick={() => nudge(true)}>+0.1 s</button>
  </div>
{/if}

{#if app.saved}
  <p>{app.saved}</p>
{/if}

{#if app.error}
  <p class="error">{app.error}</p>
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  .row + .row {
    margin-top: 0.5rem;
  }

  .song {
    font-weight: bold;
  }

  .position {
    min-width: 5.5rem;
    font-variant-numeric: tabular-nums;
  }

  p {
    margin: 0.5rem 0 0;
  }

  .error {
    color: var(--error);
  }
</style>