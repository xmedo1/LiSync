<script lang="ts">
  import "@fontsource-variable/inter";
  import "@fontsource-variable/jetbrains-mono";
  import "#lib/theme.css";
  import PlayerBar from "#lib/PlayerBar.svelte";
  import PreviewTab from "#lib/PreviewTab.svelte";
  import SettingsDialog from "#lib/SettingsDialog.svelte";
  import ShortcutsDialog from "#lib/ShortcutsDialog.svelte";
  import SyncTab from "#lib/SyncTab.svelte";
  import TextTab from "#lib/TextTab.svelte";
  import Toast from "#lib/Toast.svelte";
  import TopBar from "#lib/TopBar.svelte";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Waveform from "#lib/Waveform.svelte";
    import {
    app,
    applyTextSize,
    call,
    deleteLine,
    insertLine,
    joinWithNext,
    loadSettings,
    openDropped,
    moveNext,
    redo,
    save,
    seekStep,
    setTextSize,
    settings,
    stamp,
    startEditing,
    stepTextSize,
    undo,
    unstamp,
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
    applyTextSize(settings.textSize);
  });

  let dropping = $state(false);

  $effect(() => {
    const stopListening = getCurrentWebview().onDragDropEvent((event) => {
      const type = event.payload.type;
      dropping = type === "enter" || type === "over";
      if (event.payload.type === "drop") {
        openDropped(event.payload.paths);
      }
    });
    return () => {
      stopListening.then((stop) => stop());
    };
  });

  $effect(() => {
    const timer = setInterval(updatePosition, 100);
    return () => clearInterval(timer);
  });

  function onKeyDown(event: KeyboardEvent) {
    if (document.querySelector("dialog[open]")) {
      return;
    }
    if (event.ctrlKey && ["+", "=", "-", "0"].includes(event.key)) {
      event.preventDefault();
      if (event.key === "0") {
        setTextSize("normal");
      } else {
        stepTextSize(event.key !== "-");
      }
      return;
    }
    const syncing = app.tab === "sync";
    // while typing, keys belong to the text field, only shortcuts with Ctrl still work
    const typing =
      (event.target instanceof HTMLInputElement && event.target.type === "text") ||
      event.target instanceof HTMLTextAreaElement;
    if (typing && !(event.ctrlKey && event.key === "s")) {
      return;
    }
    if (event.key === "ArrowLeft" || event.key === "ArrowRight") {
      event.preventDefault();
      seekStep(event.key === "ArrowRight");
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
    if (event.key === "?") {
      event.preventDefault();
      app.shortcutsOpen = true;
    } else if (event.key === " ") {
      event.preventDefault();
      call("toggle_pause");
    } else if (syncing && event.key === "Enter" && event.ctrlKey) {
      event.preventDefault();
      insertLine();
    } else if (syncing && event.key === "Enter") {
      event.preventDefault();
      stamp();
    } else if (syncing && event.key === "Backspace") {
      event.preventDefault();
      unstamp();
    } else if (syncing && event.key === "F2") {
      event.preventDefault();
      startEditing();
    } else if (syncing && event.key === "Delete") {
      event.preventDefault();
      deleteLine();
    } else if (syncing && event.ctrlKey && event.key.toLowerCase() === "j") {
      event.preventDefault();
      joinWithNext();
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
  {#if app.tab === "sync"}
    <SyncTab />
  {:else if app.tab === "preview"}
    <PreviewTab />
  {:else}
    <TextTab />
  {/if}
  <div class="bottom">
    <Toast />
    <Waveform />
    <PlayerBar />
  </div>
</main>

<ShortcutsDialog />
<SettingsDialog />

{#if dropping}
  <div class="drop-overlay">
    <span class="drop-title">Drop to open</span>
    <span>An audio file, lyrics (.txt or .lrc), or both</span>
  </div>
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    box-sizing: border-box;
    height: 100vh;
  }

  .framed {
    border: 1px solid var(--window-border);
  }

  .bottom {
    position: relative;
    margin-top: auto;
    border-top: 1px solid var(--border);
    background: var(--surface);
  }

  .drop-overlay {
    position: fixed;
    inset: 12px;
    z-index: 2;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 6px;
    border: 2px dashed var(--accent);
    border-radius: var(--radius);
    background: color-mix(in srgb, var(--background) 85%, transparent);
    color: var(--muted);
    pointer-events: none;
  }

  .drop-title {
    color: var(--text);
    font-size: 22px;
    font-weight: 700;
  }
</style>
