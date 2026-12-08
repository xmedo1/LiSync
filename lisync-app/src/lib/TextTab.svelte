<script lang="ts">
  import { tick } from "svelte";
  import {
    app,
    deleteLine,
    editLine,
    insertLine,
    mergeLine,
    redo,
    setDetails,
    splitLine,
    undo,
    type Details,
  } from "#lib/app.svelte.js";
  
  let inserting: number | null = $state(null);
  const inputs: HTMLInputElement[] = [];

  function startInsert(below: boolean) {
    if (app.selected === null) {
      inserting = app.lyrics.lines.length;
    } else {
      inserting = below ? app.selected + 1 : app.selected;
    }
  }

  async function finishInsert(text: string, another: boolean) {
    if (inserting === null) {
      return;
    }
    const index = inserting;
    inserting = null;
    if (text.trim() === "") {
      return;
    }
    await insertLine(index, text);
    if (another) {
      inserting = index + 1;
    }
  }

  function onNewLineKey(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (event.key === "Enter") {
      finishInsert(event.currentTarget.value, true);
    } else if (event.key === "Escape") {
      inserting = null;
    }
  }

  async function onLineKey(event: KeyboardEvent & { currentTarget: HTMLInputElement }, index: number) {
    const input = event.currentTarget;
    const start = input.selectionStart ?? 0;
    const end = input.selectionEnd ?? 0;
    const length = input.value.length;
    const lastLine = app.lyrics.lines.length - 1;
    const typed = input.value !== app.lyrics.lines[index].text;
    const key = event.key.toLowerCase();
    const undoKey = event.ctrlKey && key === "z" && !event.shiftKey;
    const redoKey = event.ctrlKey && (key === "y" || (key === "z" && event.shiftKey));

    if (undoKey || redoKey) {
      event.preventDefault();
      if (undoKey && typed) {
        input.value = app.lyrics.lines[index].text;
      } else if (undoKey) {
        undo();
      } else if (!typed) {
        redo();
      }
    } else if (event.key === "Enter") {
      event.preventDefault();
      const before = input.value.slice(0, start);
      const after = input.value.slice(end);
      if (before.trim() === "") {
        inserting = index;
      } else if (after.trim() === "") {
        inserting = index + 1;
      } else {
        await splitLine(index, before, after);
        focusLine(index + 1, 0);
      }
    } else if (event.key === "Backspace" && end === 0 && index > 0) {
      event.preventDefault();
      const aboveLength = app.lyrics.lines[index - 1].text.length;
      if (input.value.trim() === "") {
        await deleteLine(index);
        focusLine(index - 1, aboveLength);
      } else {
        await saveLine(input, index);
        await mergeLine(index - 1);
        focusLine(index - 1, aboveLength + 1);
      }
    } else if (event.key === "Delete" && start === length && index < lastLine) {
      event.preventDefault();
      await saveLine(input, index);
      const joinAt = app.lyrics.lines[index].text.length + 1;
      await mergeLine(index);
      focusLine(index, joinAt);
    }
  }

  function onLineChange(event: Event & { currentTarget: HTMLInputElement }, index: number) {
    const input = event.currentTarget;
    if (input.value.trim() === "") {
      input.value = app.lyrics.lines[index].text;
      return;
    }
    saveLine(input, index);
  }

  async function saveLine(input: HTMLInputElement, index: number) {
    if (input.value.trim() !== "" && input.value !== app.lyrics.lines[index].text) {
      await editLine(index, input.value);
    }
  }

  async function focusLine(index: number, cursor: number) {
    await tick();
    inputs[index]?.focus();
    inputs[index]?.setSelectionRange(cursor, cursor);
  }

  function onDetailChange(event: Event & { currentTarget: HTMLInputElement }, field: keyof Details) {
    setDetails({ ...app.lyrics.details, [field]: event.currentTarget.value });
  }

  function deleteSelected() {
    if (app.selected !== null) {
      deleteLine(app.selected);
    }
  }

  function focus(element: HTMLElement) {
    element.focus();
  }
</script>

{#snippet newLine()}
  <li class="new">
    <input
      placeholder="New line"
      onkeydown={onNewLineKey}
      onblur={(event) => finishInsert(event.currentTarget.value, false)}
      {@attach focus}
    />
  </li>
{/snippet}

<section>
  <div class="details">
    <label>
      Title
      <input value={app.lyrics.details.title} onchange={(event) => onDetailChange(event, "title")} />
    </label>
    <label>
      Artist
      <input value={app.lyrics.details.artist} onchange={(event) => onDetailChange(event, "artist")} />
    </label>
    <label>
      Album
      <input value={app.lyrics.details.album} onchange={(event) => onDetailChange(event, "album")} />
    </label>
  </div>
  <div class="tools">
    <button onclick={() => startInsert(false)}>Add above</button>
    <button onclick={() => startInsert(true)}>Add below</button>
    <button onclick={deleteSelected} disabled={app.selected === null}>Delete</button>
    <span class="hint">
      <span><kbd>Enter</kbd> new line or split</span>
      <span><kbd>Backspace</kbd> at the start: join with the line above</span>
      <span><kbd>Esc</kbd> stop adding</span>
    </span>
  </div>
  <ol>
    {#each app.lyrics.lines as line, index}
      {#if inserting === index}
        {@render newLine()}
      {/if}
      <li class:selected={index === app.selected}>
        <input
          bind:this={inputs[index]}
          value={line.text}
          onfocus={() => (app.selected = index)}
          onkeydown={(event) => onLineKey(event, index)}
          onchange={(event) => onLineChange(event, index)}
        />
      </li>
    {/each}
    {#if inserting === app.lyrics.lines.length}
      {@render newLine()}
    {/if}
  </ol>
  {#if app.lyrics.lines.length === 0 && inserting === null}
    <p class="empty">No lyrics yet. Open them with the button at the top, or add the first line.</p>
  {/if}
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }

  .details {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: 0.5rem 1rem;
    padding: 0.75rem 1rem 0;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  .details input {
    border-color: var(--border);
    color: var(--text);
    font-size: 1rem;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }

  .hint {
    display: flex;
    flex-basis: 100%;
    flex-wrap: wrap;
    gap: 0.4rem 1.25rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  .empty {
    margin: 2rem 1rem;
    color: var(--muted);
    text-align: center;
  }

  ol {
    margin: 0;
    padding: 0.5rem 1rem 0.5rem 3rem;
  }

  input {
    box-sizing: border-box;
    width: 100%;
    padding: 0.15rem 0.5rem;
    border: 1px solid transparent;
    border-radius: 0.25rem;
    background: none;
    color: inherit;
    font: inherit;
  }

  input:focus {
    border-color: var(--accent);
    outline: none;
  }

  .selected input {
    border-color: var(--border);
  }

  .new input {
    border-style: dashed;
    border-color: var(--accent);
  }
</style>