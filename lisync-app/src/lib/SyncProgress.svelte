<script lang="ts">
  import { app } from "#lib/app.svelte.js";

  const total = $derived(app.lyrics.lines.length);
  const synced = $derived(app.lyrics.lines.filter((line) => line.time !== null).length);
</script>

{#if total > 0}
  <div class="progress">
    <progress max={total} value={synced}></progress>
    <span>{synced} / {total} synced</span>
  </div>
{/if}

<style>
  .progress {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-top: 0.5rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  progress {
    flex: 1;
    height: 0.4rem;
    border: none;
    border-radius: 0.2rem;
    background: var(--border);
    appearance: none;
  }

  progress::-webkit-progress-bar {
    border-radius: 0.2rem;
    background: var(--border);
  }

  progress::-webkit-progress-value {
    border-radius: 0.2rem;
    background: var(--accent);
  }

  span {
    font-variant-numeric: tabular-nums;
  }
</style>