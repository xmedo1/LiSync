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
  import { withKeys } from "#lib/shortcuts.js";

  const target = $derived(nudgeTarget());
  const selected = $derived(app.lyrics.next < app.lyrics.lines.length ? app.lyrics.next : null);

  function keepFocus(event: MouseEvent) {
    event.preventDefault();
  }
  const step = $derived(formatStep(settings.sync.nudgeMs));
</script>

<div class="toolbar" role="toolbar" aria-label="Line">
  <span class="label">Line {selected === null ? "–" : selected + 1}</span>
  <button
    onclick={() => startEditing()}
    disabled={selected === null || app.editing !== null}
    title={`${withKeys("Edit the text", "editLine")} or double-click`}
  >
    Edit
  </button>
  <button onclick={insertLine} title={withKeys("Insert a line below", "insertLine")}>
    Insert
  </button>
  <button
    onmousedown={keepFocus}
    onclick={splitEditedLine}
    disabled={app.editing === null}
    title={withKeys("Split at the cursor while editing", "splitLine")}
  >
    Split
  </button>
  <button
    onclick={joinWithNext}
    disabled={selected === null || selected + 1 >= app.lyrics.lines.length}
    title={withKeys("Join with the next line", "joinLines")}
  >
    Join
  </button>
  <button
    onclick={deleteLine}
    disabled={selected === null}
    title={withKeys("Delete the line", "deleteLine")}
  >
    Delete
  </button>
  <button
    class="play"
    onclick={playLine}
    disabled={target === null}
    title={withKeys("Play from its time to the next line, then pause", "playLine")}
  >
    <Play size={14} />
    Play
  </button>
  <div class="group">
    <span class="label">Time</span>
    <button
      onclick={() => nudge(false)}
      disabled={target === null}
      title={withKeys(`Move the time ${step} earlier`, "nudgeEarlier")}
    >
      −{step}
    </button>
    <button
      onclick={() => nudge(true)}
      disabled={target === null}
      title={withKeys(`Move the time ${step} later`, "nudgeLater")}
    >
      +{step}
    </button>
    <span class="label later">...and later</span>
    <button
      onclick={() => shiftFrom(false)}
      disabled={target === null}
      title={withKeys(`Move this and every later time ${step} earlier`, "shiftEarlier")}
    >
      −{step}
    </button>
    <button
      onclick={() => shiftFrom(true)}
      disabled={target === null}
      title={withKeys(`Move this and every later time ${step} later`, "shiftLater")}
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