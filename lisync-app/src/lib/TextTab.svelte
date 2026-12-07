<script lang="ts">
  import { app } from "#lib/app.svelte.js";
</script>

<section>
  {#if app.lyrics.lines.length === 0}
    <p class="empty">No lyrics yet. Open them with the button at the top.</p>
  {:else}
    <ol>
      {#each app.lyrics.lines as line, index}
        <li class:selected={index === app.selected}>
          <button onclick={() => (app.selected = index)}>{line.text}</button>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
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

  .selected {
    border-color: var(--accent);
  }
</style>