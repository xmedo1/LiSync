<script lang="ts">
  import { tick } from "svelte";
  import {
    app,
    bracketsToParentheses,
    clearLyrics,
    openLyrics,
    outOfOrder,
    redo,
    removeEmptyLines,
    removeSectionLabels,
    setText,
    settings,
    undo,
    type Line,
  } from "#lib/app.svelte.js";
  import SongPanel from "#lib/SongPanel.svelte";

  const total = $derived(app.lyrics.lines.length);
  const synced = $derived(app.lyrics.lines.filter((line) => line.time !== null).length);
  const edited = $derived(app.lyrics.lines.filter((line) => line.edited).length);
  const breaks = $derived(app.lyrics.lines.filter((line) => line.text === "").length);
  const lastSynced = $derived(app.lyrics.lines.findLastIndex((line) => line.time !== null));
  const unsynced = $derived(app.lyrics.lines.filter((line, index) => isNew(line, index)).length);
  const early = $derived(outOfOrder(app.lyrics.lines));
  const withBrackets = $derived(app.lyrics.labelLines + app.lyrics.bracketLines);
  let scrollTop = $state(0);

  function isNew(line: Line, index: number) {
    return line.text !== "" && line.time === null && index < lastSynced;
  }

  const rows = $derived.by(() => {
    const texts = app.text.split("\n");
    const breaks = settings.sync.emptyLinesAreBreaks;
    const rows: (number | null)[] = [];
    let index = 0;
    let previousEmpty = true;
    for (const text of texts) {
      const empty = text.trim() === "";
      if (empty && (previousEmpty || !breaks)) {
        rows.push(null);
      } else {
        rows.push(index);
        index += 1;
      }
      previousEmpty = empty;
    }
    const last = rows.findLastIndex((row) => row !== null);
    if (last !== -1 && texts[last].trim() === "") {
      rows[last] = null;
    }
    return rows;
  });

  async function onKeyDown(event: KeyboardEvent & { currentTarget: HTMLTextAreaElement }) {
    const key = event.key.toLowerCase();
    const undoKey = event.ctrlKey && key === "z" && !event.shiftKey;
    const redoKey = event.ctrlKey && (key === "y" || (key === "z" && event.shiftKey));
    if (!undoKey && !redoKey) {
      return;
    }
    event.preventDefault();
    const textArea = event.currentTarget;
    const cursor = textArea.selectionStart;
    if (undoKey) {
      await undo();
    } else {
      await redo();
    }
    await tick();
    textArea.setSelectionRange(cursor, cursor);
  }
</script>

<section>
  <SongPanel />
  <div class="bar">
    <span class="heading">Lyrics</span>
    {#if total > 0}
      <span class="count">{total} {total === 1 ? "line" : "lines"} · {synced} synced</span>
    {:else}
      <span class="count">Paste or type them below, one lyric line per line</span>
    {/if}
    {#if edited > 0}
      <span class="count legend">
        <span class="mark edited"></span>
        {edited} edited, time kept
      </span>
    {/if}
    {#if unsynced > 0}
      <span class="count legend">
        <span class="mark new"></span>
        {unsynced} new, not synced yet
      </span>
    {/if}
    <span class="spacer"></span>
    {#if breaks > 0}
      <button onclick={removeEmptyLines} title="Takes out the breaks between verses, with their times">
        Remove empty lines
      </button>
    {/if}
    <button
      onclick={clearLyrics}
      disabled={total === 0}
      title="Remove all lines"
    >
      Clear
    </button>
    <button onclick={() => openLyrics()} title="Plain text (.txt), or an LRC file synced before">
      Load lyrics...
    </button>
  </div>
  {#if withBrackets > 0}
    <div class="brackets" role="status">
      <span class="warning">
        Lines with square brackets: {withBrackets}. Players may read them as LRC tags.
      </span>
      {#if app.lyrics.labelLines > 0}
        <button
          title={settings.sync.emptyLinesAreBreaks
            ? "Lines like [Chorus] become empty lines between verses"
            : "Lines like [Chorus] are taken out"}
          onclick={removeSectionLabels}
        >
          Remove labels like [Chorus] ({app.lyrics.labelLines})
        </button>
      {/if}
      {#if app.lyrics.bracketLines > 0}
        <button onclick={bracketsToParentheses}>Change [ ] to ( )</button>
      {/if}
    </div>
  {/if}
  <div class="editor">
    <div class="gutter" aria-hidden="true">
      <div style:transform="translateY({-scrollTop}px)">
        {#each rows as index, row (row)}
          {@const line = index === null ? undefined : app.lyrics.lines[index]}
          <div class="row">
            {#if index !== null}
              <span
                class="mark"
                class:edited={line?.edited}
                class:new={line !== undefined && isNew(line, index)}
              ></span>
              <span class="number">{index + 1}</span>
              <span
                class="time"
                class:synced={line?.time}
                class:edited={line?.edited}
                class:early={early[index]}
              >
                {line?.time ?? "--:--.--"}
              </span>
            {/if}
          </div>
        {/each}
      </div>
    </div>
    <textarea
      aria-label="Lyrics"
      spellcheck="false"
      wrap="off"
      placeholder={"Paste or type the lyrics here...\n\nAn empty line between verses is a break, which you can sync too."}
      value={app.text}
      oninput={(event) => setText(event.currentTarget.value)}
      onkeydown={onKeyDown}
      onscroll={(event) => (scrollTop = event.currentTarget.scrollTop)}
    ></textarea>
  </div>
</section>

<style>
  section {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    overflow-y: auto;
  }

  .bar {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0.75rem 1rem 0;
  }

  .heading {
    font-weight: 600;
  }

  .count {
    color: var(--muted);
    font-size: 12px;
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .legend .mark {
    height: 10px;
  }

  .spacer {
    flex: 1;
  }

  .brackets {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
    margin: 0.75rem 1rem 0;
    padding: 8px 8px 8px 12px;
    border-left: 3px solid var(--edited);
    border-radius: var(--radius-small);
    background: color-mix(in srgb, var(--edited) 10%, transparent);
    font-size: 13px;
  }

  .warning {
    flex: 1;
  }

  .brackets button {
    height: 28px;
    padding: 0 10px;
    font-size: 13px;
  }

  .editor {
    display: flex;
    flex: 1;
    min-height: 220px;
    margin: 0.75rem 1rem;
    overflow: hidden;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
  }

  .editor:focus-within {
    border-color: var(--accent);
  }

  .gutter {
    flex-shrink: 0;
    width: 112px;
    padding: 12px 0;
    overflow: hidden;
    border-right: 1px solid var(--border);
    background: var(--background);
  }

  .row {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 24px;
    padding: 0 10px 0 6px;
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .mark {
    width: 3px;
    height: 18px;
    border-radius: 2px;
  }

  .mark.edited {
    background: var(--edited);
  }

  .mark.new {
    background: var(--accent);
  }

  .number {
    width: 2.5ch;
    color: var(--faint);
    text-align: right;
  }

  .time {
    color: var(--faint);
  }

  .time.synced {
    color: var(--accent);
  }

  .time.edited {
    color: var(--edited);
  }

  .time.early {
    color: var(--error);
    font-weight: 600;
  }

  textarea {
    flex: 1;
    padding: 12px 14px;
    border: none;
    background: none;
    color: var(--text);
    font: inherit;
    line-height: 24px;
    resize: none;
  }

  textarea:focus {
    outline: none;
  }
</style>