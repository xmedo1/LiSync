<script lang="ts">
  import { app } from "#lib/app.svelte.js";

  const items: HTMLLIElement[] = [];

  $effect(() => {
    if (app.current !== null) {
      items[app.current]?.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  });
</script>

<ol>
  {#each app.lyrics.lines as line, index}
    <li
      bind:this={items[index]}
      class:current={index === app.current}
      class:next={index === app.lyrics.next}
      class:selected={index === app.selected}
    >
      <button onclick={() => (app.selected = index)}>
        <span class="time">{line.time ?? "--:--.--"}</span>
        {line.text}
      </button>
    </li>
  {/each}
</ol>

<style>
  ol {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    margin: 0;
    padding: 0.5rem 1rem 0.5rem 3rem;
  }

  li {
    border: 1px solid transparent;
    border-radius: 0.25rem;
  }

  button {
    width: 100%;
    padding: 0.15rem 0.5rem;
    border: none;
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    cursor: pointer;
  }

  .time {
    margin-right: 0.75rem;
    opacity: 0.6;
    font-variant-numeric: tabular-nums;
  }

  .current {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .selected {
    border-color: var(--accent);
  }

  .next {
    color: var(--accent);
    font-weight: bold;
  }
</style>