<script lang="ts">
  import Keys from "#lib/Keys.svelte";
  import { app } from "#lib/app.svelte.js";

  const total = $derived(app.lyrics.lines.length);
  const synced = $derived(app.lyrics.lines.filter((line) => line.time !== null).length);
</script>

<div class="status">
  <span class="count">{synced} / {total} synced</span>
  <progress max={Math.max(total, 1)} value={synced}></progress>
  <span class="keys">
    <span><Keys action="stamp" /> stamp</span>
    <span><Keys action="unstamp" /> undo stamp</span>
    <span><Keys action="previousLine" /> <Keys action="nextLine" /> skip</span>
    <span><Keys action="playPause" /> play / pause</span>
  </span>
</div>

<style>
  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    color: var(--muted);
    font-size: 13px;
  }

  .count {
    color: var(--text);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  progress {
    width: 120px;
    height: 6px;
    border: none;
    border-radius: 3px;
    background: var(--surface-2);
    appearance: none;
  }

  progress::-webkit-progress-bar {
    border-radius: 3px;
    background: var(--surface-2);
  }

  progress::-webkit-progress-value {
    border-radius: 3px;
    background: var(--accent);
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    margin-left: auto;
  }
</style>