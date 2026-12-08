<script lang="ts">
  import { app, call } from "#lib/app.svelte.js";

  const items: HTMLLIElement[] = [];
  const synced = $derived(app.lyrics.lines.some((line) => line.seconds !== null));

  function seekTo(seconds: number) {
    app.seconds = seconds;
    call("seek_to", { seconds });
  }

  $effect(() => {
    if (app.current !== null) {
      items[app.current]?.scrollIntoView({ block: "center", behavior: "smooth" });
    }
  });
</script>

<section>
  {#if synced}
    <ol>
      {#each app.lyrics.lines as line, index}
        {#if line.seconds !== null}
          {@const seconds = line.seconds}
          <li bind:this={items[index]} class:current={index === app.current}>
            <button onclick={() => seekTo(seconds)}>{line.text}</button>
          </li>
        {/if}
      {/each}
    </ol>
  {:else}
    <p class="empty">Nothing is synced yet. Stamp the lines in the Sync tab to see them here.</p>
  {/if}
</section>

<style>
  section {
    flex: 1;
    min-height: 0;
    overflow-x: hidden;
    overflow-y: auto;
  }

  ol {
    margin: 0;
    padding: 40vh 1.5rem;
    list-style: none;
    text-align: center;
  }

  li {
    margin: 0.6rem 0;
    color: var(--muted);
    font-size: 1.35rem;
    transition:
      color 0.2s,
      transform 0.2s;
  }

  button {
    padding: 0.1rem 0.5rem;
    border: none;
    border-radius: 0.4rem;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }

  button:hover {
    color: var(--text);
  }

  .current {
    color: var(--text);
    font-weight: 700;
    transform: scale(1.08);
  }

  .empty {
    margin: 2rem 1rem;
    color: var(--muted);
    text-align: center;
  }
</style>