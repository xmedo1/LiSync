<script lang="ts">
  import { app, nudge } from "#lib/app.svelte.js";
</script>

{#if app.selected !== null}
  <div class="row">
    <span>Line {app.selected + 1}</span>
    <button onclick={() => nudge(false)}>-0.1 s</button>
    <button onclick={() => nudge(true)}>+0.1 s</button>
  </div>
{/if}

{#if app.saved}
  <p>{app.saved}</p>
{/if}

{#if app.error}
  <p class="error">{app.error}</p>
{/if}

<style>
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
  }

  p {
    margin: 0.5rem 0 0;
  }

  .error {
    color: var(--error);
  }
</style>