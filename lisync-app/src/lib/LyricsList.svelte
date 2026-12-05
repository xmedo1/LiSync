<script lang="ts">
  import { app } from "#lib/app.svelte.js";
</script>

<ol>
  {#each app.lyrics.lines as line, index}
    <li class:next={index === app.lyrics.next}>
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
    padding: 0.15rem 0;
  }

  .time {
    margin-right: 0.75rem;
    opacity: 0.6;
    font-variant-numeric: tabular-nums;
  }

  .next {
    color: var(--accent);
    font-weight: bold;
  }
</style>