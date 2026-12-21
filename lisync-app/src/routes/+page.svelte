<script lang="ts">
  import "@fontsource-variable/inter";
  import "@fontsource-variable/jetbrains-mono";
  import "#lib/theme.css";
  import FolderPanel from "#lib/FolderPanel.svelte";
  import PlayerBar from "#lib/PlayerBar.svelte";
  import PreviewTab from "#lib/PreviewTab.svelte";
  import LrclibDialog from "#lib/LrclibDialog.svelte";
  import SettingsDialog from "#lib/SettingsDialog.svelte";
  import ShortcutsDialog from "#lib/ShortcutsDialog.svelte";
  import SyncTab from "#lib/SyncTab.svelte";
  import TextTab from "#lib/TextTab.svelte";
  import Toast from "#lib/Toast.svelte";
  import TopBar from "#lib/TopBar.svelte";
  import { listen } from "@tauri-apps/api/event";
  import { getCurrentWebview } from "@tauri-apps/api/webview";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import Waveform from "#lib/Waveform.svelte";
  import {
    app,
    applyAccentIcon,
    applyTextSize,
    call,
    changeSpeed,
    deleteLine,
    insertLine,
    joinWithNext,
    loadSettings,
    moveNext,
    nudge,
    openDropped,
    openSettings,
    playLine,
    redo,
    save,
    seekStep,
    setTextSize,
    settings,
    shiftFrom,
    splitEditedLine,
    stamp,
    startEditing,
    stepTextSize,
    toggleFolder,
    undo,
    unstamp,
    updatePosition,
  } from "#lib/app.svelte.js";
  import { describeError } from "#lib/errors.js";
  import { t } from "#lib/i18n/index.svelte.js";
  import { actionOf, keysOfEvent, repeats, type Action } from "#lib/shortcuts.js";

  void loadSettings();

  void getCurrentWindow()
    .isDecorated()
    .then((decorated) => (app.systemFrame = decorated));

  $effect.pre(() => {
    document.documentElement.dataset.theme = settings.theme;
    document.documentElement.dataset.accent = settings.accent;
  });

  $effect(() => {
    void applyTextSize(settings.textSize);
  });

  $effect(() => {
    void settings.accent;
    void applyAccentIcon();
  });

  let dropping = $state(false);

  $effect(() => {
    const stopListening = getCurrentWebview().onDragDropEvent((event) => {
      const type = event.payload.type;
      dropping = type === "enter" || type === "over";
      if (event.payload.type === "drop") {
        void openDropped(event.payload.paths);
      }
    });
    return () => {
      void stopListening.then((stop) => stop());
    };
  });

  $effect(() => {
    const stopListening = listen("save-failed", (event) => {
      app.error = describeError(event.payload);
    });
    return () => {
      void stopListening.then((stop) => stop());
    };
  });

  let sessionTimer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    void app.lyrics;
    void app.song;
    clearTimeout(sessionTimer);
    sessionTimer = setTimeout(() => void call("keep_session"), 2000);
  });

  $effect(() => {
    const timer = setInterval(() => void updatePosition(), 100);
    return () => clearInterval(timer);
  });

  const SYNC_TAB_ONLY: Action[] = [
    "stamp",
    "unstamp",
    "previousLine",
    "nextLine",
    "playLine",
    "editLine",
    "insertLine",
    "splitLine",
    "joinLines",
    "deleteLine",
    "nudgeEarlier",
    "nudgeLater",
    "shiftEarlier",
    "shiftLater",
  ];

  const run: Record<Action, () => unknown> = {
    playPause: () => call("toggle_pause"),
    seekBack: () => seekStep(false),
    seekForward: () => seekStep(true),
    slower: () => changeSpeed(false),
    faster: () => changeSpeed(true),
    stamp: () => stamp(),
    unstamp: () => unstamp(),
    previousLine: () => moveNext(false),
    nextLine: () => moveNext(true),
    playLine: () => playLine(),
    editLine: () => startEditing(),
    insertLine: () => insertLine(),
    splitLine: () => splitEditedLine(),
    joinLines: () => joinWithNext(),
    deleteLine: () => deleteLine(),
    nudgeEarlier: () => nudge(false),
    nudgeLater: () => nudge(true),
    shiftEarlier: () => shiftFrom(false),
    shiftLater: () => shiftFrom(true),
    undo: () => undo(),
    redo: () => redo(),
    save: () => save(),
    folder: () => toggleFolder(),
    settings: () => openSettings(),
    help: () => (app.shortcutsOpen = true),
  };

  function onKeyDown(event: KeyboardEvent) {
    if (document.querySelector("dialog[open]") || app.folderOpen) {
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
    const keys = keysOfEvent(event);
    const action = keys === null ? null : actionOf(keys);
    if (action === null) {
      return;
    }
    const typing =
      (event.target instanceof HTMLInputElement && event.target.type === "text") ||
      event.target instanceof HTMLTextAreaElement;
    if (typing) {
      const withModifier = event.ctrlKey || event.altKey;
      const allowed = action === "save" || action === "folder" || action === "settings";
      if (!withModifier || !allowed) {
        return;
      }
    }
    if (SYNC_TAB_ONLY.includes(action) && app.tab !== "sync") {
      return;
    }
    event.preventDefault();
    if (!event.repeat || repeats(action)) {
      void run[action]();
    }
  }

  function blockMenu(event: MouseEvent) {
    if (!import.meta.env.DEV) {
      event.preventDefault();
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} oncontextmenu={blockMenu} />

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

<FolderPanel />
<ShortcutsDialog />
<SettingsDialog />
<LrclibDialog />

{#if dropping}
  <div class="drop-overlay">
    <span class="drop-title">{t("dropToOpen")}</span>
    <span>{t("dropWhat")}</span>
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
