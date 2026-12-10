<script lang="ts">
  import { tick } from "svelte";
  import { app, clearLyrics, openLyrics, redo, setText, undo } from "#lib/app.svelte.js";
  import SongPanel from "#lib/SongPanel.svelte";

  const total = $derived(app.lyrics.lines.length);
  const synced = $derived(app.lyrics.lines.filter((line) => line.time !== null).length);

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
    {/if}
    <button
      class="clear"
      onclick={clearLyrics}
      disabled={total === 0}
      title="Remove all lines"
    >
      Clear
    </button>
    <button onclick={openLyrics}>Load lyrics…</button>
  </div>
  <textarea
    aria-label="Lyrics"
    spellcheck="false"
    wrap="off"
    placeholder={"Paste or type the lyrics here.\n\n"}
    value={app.text}
    oninput={(event) => setText(event.currentTarget.value)}
    onkeydown={onKeyDown}
  ></textarea>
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

  .clear {
    margin-left: auto;
  }

  textarea {
    flex: 1;
    min-height: 220px;
    margin: 0.75rem 1rem;
    padding: 12px 14px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
    font: inherit;
    font-size: 15px;
    line-height: 24px;
    resize: none;
  }

  textarea::placeholder {
    color: var(--faint);
  }

  textarea:focus {
    border-color: var(--accent);
    outline: none;
  }
</style>