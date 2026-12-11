<script lang="ts">
  import { Play } from "@lucide/svelte";
  import {
    app,
    deleteLine,
    formatStep,
    insertLine,
    joinWithNext,
    nudge,
    nudgeTarget,
    playLine,
    settings,
    shiftFrom,
    splitEditedLine,
    startEditing,
  } from "#lib/app.svelte.js";

  const target = $derived(nudgeTarget());
  const selected = $derived(app.lyrics.next < app.lyrics.lines.length ? app.lyrics.next : null);
  const step = $derived(formatStep(settings.sync.nudgeMs));

  function keepFocus(event: MouseEvent) {
    event.preventDefault();
  }
</script>

<div class="toolbar" role="toolbar" aria-label="Line">
  <span class="label">Line {selected === null ? "–" : selected + 1}</span>
  <button
    onclick={() => startEditing()}
    disabled={selected === null || app.editing !== null}
    title="Edit the text (F2 or double-click)"
  >
    Edit
  </button>
  <button onclick={insertLine} title="Insert a line below (Ctrl+Enter)">Insert</button>
  <button
    onmousedown={keepFocus}
    onclick={splitEditedLine}
    disabled={app.editing === null}
    title="Split at the cursor while editing (Ctrl+Shift+S)"
  >
    Split
  </button>
  <button
    onclick={joinWithNext}
    disabled={selected === null || selected + 1 >= app.lyrics.lines.length}
    title="Join with the next line (Ctrl+J)"
  >
    Join
  </button>
  <button onclick={deleteLine} disabled={selected === null} title="Delete the line (Delete)">
    Delete
  </button>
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
      title={`Move the time ${step} earlier`}
    >
      −{step}
    </button>
    <button
      onclick={() => nudge(true)}
      disabled={target === null}
      title={`Move the time ${step} later`}
    >
      +{step}
    </button>
    <span class="label later">…and later</span>
    <button
      onclick={() => shiftFrom(false)}
      disabled={target === null}
      title={`Move this and every later time ${step} earlier`}
    >
      −{step}
    </button>
    <button
      onclick={() => shiftFrom(true)}
      disabled={target === null}
      title={`Move this and every later time ${step} later`}
    >
      +{step}
    </button>
  </div>
</div>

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
</style>