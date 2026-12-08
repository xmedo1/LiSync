<script lang="ts">
  import { Pause, Play, RotateCcw, RotateCw, Volume2, VolumeX } from "@lucide/svelte";
  import {
    app,
    call,
    saveSettings,
    setSpeed,
    setVolume,
    settings,
    SPEEDS,
  } from "#lib/app.svelte.js";

  function onSpeedChange(event: Event & { currentTarget: HTMLSelectElement }) {
    setSpeed(Number(event.currentTarget.value));
    saveSettings();
  }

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

  <select class="speed" value={settings.speed} onchange={onSpeedChange} aria-label="Speed" title="Speed">
    {#each SPEEDS as speed (speed)}
      <option value={speed}>{speed}×</option>
    {/each}
  </select>

  <label class="volume" title="Volume">
    {#if settings.volume === 0}
      <VolumeX />
    {:else}
      <Volume2 />
    {/if}
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={settings.volume}
      oninput={(event) => setVolume(event.currentTarget.valueAsNumber)}
      onchange={saveSettings}
      aria-label="Volume"
    />
  </label>
</footer>

<style>
  footer {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.6rem 1rem;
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

  .speed {
    margin-left: auto;
    padding: 0.3rem 0.4rem;
    border: 1px solid var(--border);
    border-radius: 0.4rem;
    background: var(--surface);
    color: var(--text);
    font: inherit;
  }

  .volume {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    color: var(--muted);
  }

  .volume :global(svg) {
    width: 1.1rem;
    height: 1.1rem;
  }

  .volume input {
    width: 7rem;
    accent-color: var(--accent);
  }
</style>