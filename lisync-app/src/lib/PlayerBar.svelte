<script lang="ts">
  import { Pause, Play, RotateCcw, RotateCw } from "@lucide/svelte";
  import { app, call } from "#lib/app.svelte.js";

  const playing = $derived(!app.paused && !app.finished);
</script>

<footer>
  <button
    class="icon"
    onclick={() => call("seek_step", { forward: false })}
    disabled={!app.song}
    aria-label="Back 5 seconds"
    title="Back 5 s"
  >
    <RotateCcw size={20} />
  </button>

  <button
    class="play primary"
    onclick={() => call("toggle_pause")}
    disabled={!app.song}
    aria-label={playing ? "Pause" : "Play"}
  >
    {#if playing}
      <Pause size={20} fill="currentColor" />
    {:else}
      <Play size={20} fill="currentColor" />
    {/if}
  </button>

  <button
    class="icon"
    onclick={() => call("seek_step", { forward: true })}
    disabled={!app.song}
    aria-label="Forward 5 seconds"
    title="Forward 5 s"
  >
    <RotateCw size={20} />
  </button>

  <span class="time">
    {app.finished ? "Finished" : app.position}
    {#if app.length}
      <span class="length">/ {app.length}</span>
    {/if}
  </span>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.6rem 1rem;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }

  button {
    display: grid;
    place-items: center;
    padding: 0;
    border-radius: 50%;
  }

  .icon {
    width: 2.25rem;
    height: 2.25rem;
    border-color: transparent;
    background: none;
  }

  .play {
    width: 2.75rem;
    height: 2.75rem;
  }

  .time {
    margin-left: 0.5rem;
    font-family: ui-monospace, monospace;
    font-size: 1.25rem;
  }

  .length {
    color: var(--muted);
    font-size: 0.9rem;
  }
</style>