<script lang="ts">
  import Controls from "#lib/Controls.svelte";
  import LyricsList from "#lib/LyricsList.svelte";
  import { call, moveNext, save, sync, updatePosition } from "#lib/app.svelte.js";

  $effect(() => {
    const timer = setInterval(updatePosition, 100);
    return () => clearInterval(timer);
  });

    function onKeyDown(event: KeyboardEvent) {
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      call("seek_step", { forward: event.key === "ArrowRight" }); // else ArrowLeft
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
  <header>
    <Controls />
            <p class="hint">Space: play/pause | ←/→: seek 5 s | Enter: set the time of the bold line | ↑/↓: skip | Backspace: take the last time back | Ctrl+S: save</p>
  </header>
  <LyricsList />
</main>

<style>
  :global(:root) {
    color-scheme: light dark;
    --accent: light-dark(#1a73e8, #8ab4f8);
    --error: light-dark(#c5221f, #f28b82);
    --border: rgb(128 128 128 / 0.4);
  }

  :global(body) {
    margin: 0;
    font-family: system-ui, sans-serif;
  }

  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
  }

  header {
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }

  .hint {
    margin: 0.5rem 0 0;
    font-size: 0.85rem;
    opacity: 0.7;
  }
</style>
