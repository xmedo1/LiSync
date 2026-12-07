<script lang="ts">
  import { app, deleteLine, editLine, insertLine } from "#lib/app.svelte.js";

  let inserting: number | null = $state(null);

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

  function onLineKey(event: KeyboardEvent, index: number) {
    if (event.key === "Enter") {
      inserting = index + 1;
    }
  }

  function onLineChange(event: Event & { currentTarget: HTMLInputElement }, index: number) {
    const input = event.currentTarget;
    if (input.value.trim() === "") {
      input.value = app.lyrics.lines[index].text;
      return;
    }
    editLine(index, input.value);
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
  <div class="tools">
    <button onclick={() => startInsert(false)}>Add above</button>
    <button onclick={() => startInsert(true)}>Add below</button>
    <button onclick={deleteSelected} disabled={app.selected === null}>Delete</button>
    <span class="hint"><kbd>Enter</kbd> new line below <kbd>Esc</kbd> stop adding</span>
  </div>
  <ol>
    {#each app.lyrics.lines as line, index}
      {#if inserting === index}
        {@render newLine()}
      {/if}
      <li class:selected={index === app.selected}>
        <input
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

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }

  .hint {
    margin-left: auto;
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