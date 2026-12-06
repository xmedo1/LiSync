<script lang="ts">
  import Controls from "#lib/Controls.svelte";
  import TopBar from "#lib/TopBar.svelte";
  import LyricsList from "#lib/LyricsList.svelte";
  import PlayerBar from "#lib/PlayerBar.svelte";
  import SyncProgress from "#lib/SyncProgress.svelte";
  import Waveform from "#lib/Waveform.svelte";
  import { call, moveNext, save, sync, updatePosition } from "#lib/app.svelte.js";

  $effect(() => {
    const timer = setInterval(updatePosition, 100);
    return () => clearInterval(timer);
  });

  function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      call("seek_step", { forward: event.key === "ArrowRight" });
      return;
    }
    if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      moveNext(event.key === "ArrowDown");
      return;
    }
    if (event.repeat) {
      return;
    }
    if (event.key === " ") {
      event.preventDefault();
      call("toggle_pause");
    } else if (event.key === "Enter") {
      event.preventDefault();
      sync("stamp");
    } else if (event.key === "Backspace") {
      event.preventDefault();
      sync("unstamp");
    } else if (event.key === "s" && event.ctrlKey) {
      event.preventDefault();
      save();
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<main>
  <TopBar />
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
  <div class="bottom">
    <Waveform />
    <PlayerBar />
  </div>
</main>

<style>
  :global(:root) {
    color-scheme: light dark;
    --background: light-dark(#f6f7f9, #0f1115);
    --surface: light-dark(#ffffff, #171a21);
    --border: light-dark(#e1e4ea, #2a2f3a);
    --text: light-dark(#14171c, #e8eaf0);
    --muted: light-dark(#5f6672, #9aa3b2);
    --wave: light-dark(#c3c8d1, #3a4150);
    --wave-played: light-dark(#5fb894, #2f7d5f);
    --accent: light-dark(#047857, #34d399);
    --on-accent: light-dark(#ffffff, #06140e);
    --error: light-dark(#c5221f, #f28b82);
  }

  :global(body) {
    margin: 0;
    background: var(--background);
    color: var(--text);
    font-family: system-ui, sans-serif;
  }

  :global(button) {
    padding: 0.35rem 0.8rem;
    border: 1px solid var(--border);
    border-radius: 0.5rem;
    background: var(--surface);
    color: var(--text);
    font: inherit;
    cursor: pointer;
  }

  :global(button:hover) {
    border-color: var(--accent);
  }

  :global(button:disabled) {
    border-color: var(--border);
    opacity: 0.5;
    cursor: default;
  }

  :global(button.primary) {
    border-color: var(--accent);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 600;
  }

  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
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
  
  .bottom {
    border-top: 1px solid var(--border);
    background: var(--surface);
  }
</style>
