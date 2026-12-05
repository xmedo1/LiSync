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
    >
      <span class="time">{line.time ?? "--:--.--"}</span>
      {line.text}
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
    padding: 0.15rem 0.5rem;
    border-radius: 0.25rem;
  }

  .time {
    margin-right: 0.75rem;
    opacity: 0.6;
    font-variant-numeric: tabular-nums;
  }

  .current {
    background: color-mix(in srgb, var(--accent) 20%, transparent);
  }

  .next {
    color: var(--accent);
    font-weight: bold;
  }
</style>