<script lang="ts">
  import PlayerBar from "#lib/PlayerBar.svelte";
  import PreviewTab from "#lib/PreviewTab.svelte";
  import SyncTab from "#lib/SyncTab.svelte";
  import Tabs from "#lib/Tabs.svelte";
  import TextTab from "#lib/TextTab.svelte";
  import TopBar from "#lib/TopBar.svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Waveform from "#lib/Waveform.svelte";
  import {
    app,
    call,
    loadSettings,
    moveNext,
    redo,
    save,
    settings,
    sync,
    undo,
    updatePosition,
  } from "#lib/app.svelte.js";

  loadSettings();

  getCurrentWindow()
    .isDecorated()
    .then((decorated) => (app.systemFrame = decorated));

  $effect.pre(() => {
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.dataset.accent = settings.accent;
  });

  $effect(() => {
    const timer = setInterval(updatePosition, 100);
    return () => clearInterval(timer);
  });

  function onKeyDown(event: KeyboardEvent) {
    if (document.querySelector("dialog[open]")) {
      return;
    }
    const syncing = app.tab === "sync";
    // while typing, keys belong to the text field, only shortcuts with Ctrl still work
    const typing = event.target instanceof HTMLInputElement && event.target.type === "text";
    if (typing && !(event.ctrlKey && event.key === "s")) {
      return;
    }
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      call("seek_step", { forward: event.key === "ArrowRight" });
      return;
    }
    if (syncing && (event.key === "ArrowUp" || event.key === "ArrowDown")) {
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
    } else if (syncing && event.key === "Enter") {
      event.preventDefault();
      sync("stamp");
    } else if (syncing && event.key === "Backspace") {
      event.preventDefault();
      sync("unstamp");
    } else if (event.key === "s" && event.ctrlKey) {
      event.preventDefault();
      save();
    } else if (event.ctrlKey && event.key.toLowerCase() === "z") {
      event.preventDefault();
      if (event.shiftKey) {
        redo();
      } else {
        undo();
      }
    } else if (event.ctrlKey && event.key.toLowerCase() === "y") {
      event.preventDefault();
      redo();
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<main class:framed={!app.systemFrame}>
  <TopBar />
  <Tabs />
  {#if app.tab === "sync"}
    <SyncTab />
  {:else if app.tab === "preview"}
    <PreviewTab />
  {:else}
    <TextTab />
  {/if}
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
    --window-border: light-dark(#aab1bd, #4a5160);
    --on-accent: light-dark(#ffffff, #06140e);
    --error: light-dark(#c5221f, #f28b82);
  }

  :global(:root),
  :global([data-accent="green"]) {
    --accent: light-dark(#047857, #34d399);
    --wave-played: light-dark(#5fb894, #2f7d5f);
  }

  :global([data-accent="blue"]) {
    --accent: light-dark(#1d4ed8, #60a5fa);
    --wave-played: light-dark(#8fb0e8, #2f5a96);
  }

  :global([data-accent="violet"]) {
    --accent: light-dark(#6d28d9, #a78bfa);
    --wave-played: light-dark(#b4a3e6, #5b4a99);
  }

  :global([data-accent="orange"]) {
    --accent: light-dark(#c2410c, #fb923c);
    --wave-played: light-dark(#e8ae8c, #8f5330);
  }

  :global([data-accent="rose"]) {
    --accent: light-dark(#be123c, #fb7185);
    --wave-played: light-dark(#e89aab, #8f3d50);
  }

  :global(:root[data-theme="light"]) {
    color-scheme: light;
  }

  :global(:root[data-theme="dark"]) {
    color-scheme: dark;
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
    box-sizing: border-box;
    height: 100vh;
  }

  .framed {
    border: 1px solid var(--window-border);
  }

  :global(kbd) {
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
    margin-top: auto;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }
</style>
