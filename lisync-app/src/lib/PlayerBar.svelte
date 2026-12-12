<script lang="ts">
  import { Minus, Pause, Play, Plus, RotateCcw, RotateCw, Volume2, VolumeX } from "@lucide/svelte";
  import {
    app,
    call,
    changeSpeed,
    formatStep,
    saveSettings,
    seekStep,
    setSpeed,
    setVolume,
    settings,
    SPEEDS,
    toggleMute,
  } from "#lib/app.svelte.js";
  import { formatNumber, t } from "#lib/i18n/index.svelte.js";
  import { withKeys } from "#lib/shortcuts.js";
  const slowest = $derived(app.speed <= SPEEDS[0]);
  const fastest = $derived(app.speed >= SPEEDS[SPEEDS.length - 1]);

  const playing = $derived(!app.paused && !app.finished);
  const step = $derived(formatStep(settings.sync.seekMs));
</script>

<footer>
  <button
    class="icon"
    onclick={() => seekStep(false)}
    disabled={!app.song}
    aria-label={t("seekBack", { step })}
    title={withKeys(t("seekBack", { step }), "seekBack")}
  >
    <RotateCcw size={20} />
  </button>

  <button
    class="play primary"
    onclick={() => call("toggle_pause")}
    disabled={!app.song}
    aria-label={playing ? t("pause") : t("play")}
    title={withKeys(playing ? t("pause") : t("play"), "playPause")}
  >
    {#if playing}
      <Pause size={20} fill="currentColor" />
    {:else}
      <Play size={20} fill="currentColor" />
    {/if}
  </button>

  <button
    class="icon"
    onclick={() => seekStep(true)}
    disabled={!app.song}
    aria-label={t("seekForward", { step })}
    title={withKeys(t("seekForward", { step }), "seekForward")}
  >
    <RotateCw size={20} />
  </button>

  <span class="time">
    {app.finished ? t("finished") : app.position}
    {#if app.length}
      <span class="length">/ {app.length}</span>
    {/if}
  </span>

  <div class="speed" role="group" aria-label={t("speed")}>
    <button
      onclick={() => changeSpeed(false)}
      disabled={slowest}
      aria-label={t("slower")}
      title={withKeys(t("slower"), "slower")}
    >
      <Minus size={14} />
    </button>
    <button
      class="value"
      class:changed={app.speed !== 1}
      onclick={() => setSpeed(1)}
      title={app.speed === 1 ? t("speed") : t("normalSpeed")}
    >
      {formatNumber(app.speed)}×
    </button>
    <button
      onclick={() => changeSpeed(true)}
      disabled={fastest}
      aria-label={t("faster")}
      title={withKeys(t("faster"), "faster")}
    >
      <Plus size={14} />
    </button>
  </div>

  <div class="volume">
    <button
      class="icon"
      onclick={toggleMute}
      aria-label={settings.volume === 0 ? t("unmute") : t("mute")}
      title={settings.volume === 0 ? t("unmute") : t("mute")}
    >
      {#if settings.volume === 0}
        <VolumeX />
      {:else}
        <Volume2 />
      {/if}
    </button>
    <input
      type="range"
      min="0"
      max="1"
      step="0.01"
      value={settings.volume}
      oninput={(event) => setVolume(event.currentTarget.valueAsNumber)}
      onchange={saveSettings}
      title={t("volume")}
      aria-label={t("volume")}
    />
  </div>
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
    font-family: var(--font-mono);
    font-size: 17px;
    font-weight: 500;
  }

  .length {
    color: var(--muted);
    font-size: 13px;
  }

  .speed {
    display: flex;
    height: 30px;
    margin-left: auto;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: 8px;
    background: var(--background);
  }

  .speed button {
    width: 28px;
    border: none;
    border-radius: 0;
    background: transparent;
    color: var(--muted);
  }

  .speed button:not(:disabled):hover {
    background: var(--surface-2);
    color: var(--text);
  }

  .speed .value {
    width: 56px;
    border-inline: 1px solid var(--border);
    color: var(--text);
    font-family: var(--font-mono);
    font-size: 13px;
  }

  .speed .value.changed {
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }

  .volume {
    display: flex;
    align-items: center;
    gap: 0.25rem;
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
