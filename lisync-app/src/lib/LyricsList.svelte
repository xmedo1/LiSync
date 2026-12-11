<script lang="ts">
  import {
    app,
    cancelEditing,
    finishEditing,
    outOfOrder,
    setNext,
    splitEditedLine,
    startEditing,
    type Line,
  } from "#lib/app.svelte.js";
  import Keys from "#lib/Keys.svelte";
  import { keysOf, keysOfEvent } from "#lib/shortcuts.js";

  let list: HTMLOListElement | undefined = $state();
  const items: HTMLLIElement[] = [];
  const early = $derived(outOfOrder(app.lyrics.lines));

  function showInMiddle(index: number | null) {
    const item = index === null ? undefined : items[index];
    if (!list || !item) {
      return;
    }
    const top = item.offsetTop - list.clientHeight / 2 + item.offsetHeight / 2;
    list.scrollTo({ top, behavior: "smooth" });
  }

  $effect(() => showInMiddle(app.lyrics.next));
  $effect(() => showInMiddle(app.current));

  function focus(input: HTMLInputElement) {
    input.focus();
  }

  function onEditKey(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (event.key === "Enter") {
      finishEditing(event.currentTarget.value);
    } else if (event.key === "Escape") {
      cancelEditing();
    } else if (keysOfEvent(event) === keysOf("splitLine")) {
      splitEditedLine();
    } else {
      return;
    }
    event.preventDefault();
  }
</script>

{#snippet numberAndTime(line: Line, index: number)}
  <span class="number">{index + 1}</span>
  <span
    class="time"
    class:empty={line.time === null}
    class:edited={line.edited}
    class:early={early[index]}
    title={early[index]
      ? "Earlier than the line above"
      : line.edited
        ? "Text changed after syncing"
        : undefined}
  >
    {line.time ?? "--:--.--"}
  </span>
{/snippet}

{#if app.lyrics.lines.length === 0}
  <p class="no-lyrics">Add the lyrics in the Text tab first.</p>
{:else}
  <ol bind:this={list}>
    {#each app.lyrics.lines as line, index}
      <li
        bind:this={items[index]}
        class:current={index === app.current}
        class:next={index === app.lyrics.next}
      >
        {#if index === app.editing}
          <div class="row editing">
            {@render numberAndTime(line, index)}
            <input
              id="line-editor"
              class="text"
              spellcheck="false"
              aria-label={`Text of line ${index + 1}`}
              placeholder="Empty: an instrumental break"
              value={line.text}
              use:focus
              onkeydown={onEditKey}
              onblur={(event) => finishEditing(event.currentTarget.value)}
            />
            <span class="hint">
                {#if line.text === ""}
                  <Keys action="stamp" /> when the singing stops <Keys action="nextLine" /> skip
                {:else}
                  <Keys action="stamp" /> on the first word
                {/if}
              </span>
          </div>
        {:else}
          <button
            class="row"
            onclick={() => setNext(index)}
            ondblclick={() => startEditing(index)}
          >
            {@render numberAndTime(line, index)}
            {#if line.text === ""}
              <span class="text break">♪ break</span>
            {:else}
              <span class="text">{line.text}</span>
            {/if}
            {#if index === app.lyrics.next}
              <span class="hint">
                {#if line.text === ""}
                  <kbd>Enter</kbd> when the singing stops <kbd>↓</kbd> skip
                {:else}
                  <kbd>Enter</kbd> on the first word
                {/if}
              </span>
            {/if}
          </button>
        {/if}
      </li>
    {/each}
  </ol>
{/if}

<style>
  ol {
    position: relative;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0;
    padding: 0.5rem 1rem 40vh;
    list-style: none;
  }

  .no-lyrics {
    flex: 1;
    margin: 2rem 1rem;
    color: var(--muted);
    text-align: center;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 14px;
    width: 100%;
    min-height: 38px;
    padding: 0 10px;
    border-color: transparent;
    border-radius: var(--radius);
    background: transparent;
    text-align: left;
    white-space: normal;
  }

  .row:hover {
    border-color: var(--border);
  }

  .row.editing {
    box-sizing: border-box;
    border: 1px solid var(--accent);
  }

  input.text {
    min-width: 0;
    padding: 4px 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    color: var(--text);
    font: inherit;
  }

  input.text:focus {
    border-color: var(--accent);
    outline: none;
  }

  input.text::placeholder {
    color: var(--faint);
  }

  .number {
    width: 22px;
    color: var(--faint);
    font-size: 12px;
    text-align: right;
  }

  .time {
    width: 74px;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 13px;
  }

  .time.empty {
    color: var(--faint);
  }

  .time.edited {
    color: var(--edited);
  }

  .text {
    flex: 1;
  }

  .text.break {
    color: var(--faint);
    font-style: italic;
  }

  .hint {
    color: var(--accent);
    font-size: 12px;
  }

  .next .row {
    border-color: var(--accent);
  }

  .current .row {
    background: var(--accent-soft);
    color: var(--accent);
    font-weight: 600;
  }

  .current .time {
    color: var(--accent);
  }

  .time.early {
    color: var(--error);
    font-weight: 600;
  }
</style>