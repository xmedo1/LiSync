<script lang="ts">
  import Controls from "#lib/Controls.svelte";
  import LyricsList from "#lib/LyricsList.svelte";
  import SyncProgress from "#lib/SyncProgress.svelte";
</script>

<section>
  <div class="tools">
    <Controls />
    <SyncProgress />
    <div class="hint">
      <span><kbd>Space</kbd> play / pause</span>
      <span><kbd>←</kbd> <kbd>→</kbd> seek 5 s</span>
      <span><kbd>Enter</kbd> stamp</span>
      <span><kbd>↑</kbd> <kbd>↓</kbd> skip</span>
      <span><kbd>Backspace</kbd> undo stamp</span>
      <span><kbd>Ctrl</kbd> + <kbd>S</kbd> save</span>
    </div>
  </div>
  <LyricsList />
</section>

<style>
  section {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
  }

  .tools {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }

  .hint {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem 1.25rem;
    margin-top: 0.5rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  kbd {
    padding: 0.05rem 0.4rem;
    border: 1px solid var(--border);
    border-bottom-width: 2px;
    border-radius: 0.3rem;
    background: var(--surface);
    color: var(--text);
    font-family: ui-monospace, monospace;
    font-size: 0.8rem;
  }
</style>