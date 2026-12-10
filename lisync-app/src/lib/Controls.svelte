<script lang="ts">
  import { Play } from "@lucide/svelte";
  import { app, nudge, nudgeTarget, playLine, shiftFrom } from "#lib/app.svelte.js";

  const target = $derived(nudgeTarget());
</script>

<div class="toolbar" role="toolbar" aria-label="Line">
  <span class="label">Line {target === null ? "–" : target + 1}</span>
  <button
    class="play"
    onclick={playLine}
    disabled={target === null}
    title="Play from its time to the next line, then pause"
  >
    <Play size={14} />
    Play
  </button>
  <div class="group">
    <span class="label">Time</span>
    <button
      onclick={() => nudge(false)}
      disabled={target === null}
      title="Move the time 0.1 s earlier"
    >
      −0.1 s
    </button>
    <button
      onclick={() => nudge(true)}
      disabled={target === null}
      title="Move the time 0.1 s later"
    >
      +0.1 s
    </button>
    <span class="label later">…and later</span>
    <button
      onclick={() => shiftFrom(false)}
      disabled={target === null}
      title="Move this and every later time 0.1 s earlier"
    >
      −0.1 s
    </button>
    <button
      onclick={() => shiftFrom(true)}
      disabled={target === null}
      title="Move this and every later time 0.1 s later"
    >
      +0.1 s
    </button>
  </div>
</div>

{#if app.saved}
  <p>{app.saved}</p>
{/if}

{#if app.error}
  <p class="error">{app.error}</p>
{/if}

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .toolbar button {
    height: 28px;
    padding: 0 10px;
    font-size: 13px;
  }

  .label {
    margin-right: 4px;
    color: var(--muted);
    font-size: 12px;
  }

  .play {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .group {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-left: auto;
  }

  .label.later {
    margin-left: 8px;
  }

  p {
    margin: 0;
  }

  .error {
    color: var(--error);
  }
</style>