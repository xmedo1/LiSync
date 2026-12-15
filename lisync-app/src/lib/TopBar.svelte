<script lang="ts">
  import { Folder, Keyboard, Redo2, Save, Settings, Undo2 } from "@lucide/svelte";
  import Logo from "#lib/Logo.svelte";
  import SongCard from "#lib/SongCard.svelte";
  import WindowControls from "#lib/WindowControls.svelte";
  import {
    app,
    canSave,
    library,
    openSettings,
    outOfOrder,
    redo,
    save,
    toggleFolder,
    undo,
    type Tab,
  } from "#lib/app.svelte.js";
  import { t, type Key } from "#lib/i18n/index.svelte.js";
  import { withKeys } from "#lib/shortcuts.js";

  const tabs: { id: Tab; label: Key }[] = [
    { id: "text", label: "tabText" },
    { id: "sync", label: "tabSync" },
    { id: "preview", label: "tabPreview" },
  ];
  const early = $derived(outOfOrder(app.lyrics.lines).filter((mark) => mark).length);
</script>

<header data-tauri-drag-region="deep">
  <div class="song">
    <Logo size={36} />
    <button
      class="folder"
      class:open={app.folderOpen}
      onclick={toggleFolder}
      aria-label={t("folderPanel")}
      aria-expanded={app.folderOpen}
      title={t("folderPanel")}
    >
      <Folder />
      {#if library.folder && library.folder.total > 0}
        <span>{library.folder.done} / {library.folder.total}</span>
      {/if}
    </button>
    {#if app.song && app.tab !== "text"}
      <SongCard />
    {:else}
      <span class="app-name">LiSync</span>
    {/if}
    {#if early > 0}
      <button class="early" onclick={() => (app.tab = "sync")} title={t("outOfOrderHint")}>
        {t("outOfOrder", { count: early })}
      </button>
    {/if}
  </div>

  <div class="tabs" role="tablist">
    {#each tabs as tab, index (tab.id)}
      <button
        role="tab"
        aria-selected={app.tab === tab.id}
        class:active={app.tab === tab.id}
        onclick={() => (app.tab = tab.id)}
      >
        <span class="number">{index + 1}</span>
        {t(tab.label)}
      </button>
    {/each}
  </div>

  <div class="actions">
    <button
      class="icon"
      onclick={undo}
      disabled={!app.lyrics.canUndo}
      aria-label={t("undo")}
      title={withKeys(t("undo"), "undo")}
    >
      <Undo2 />
    </button>
    <button
      class="icon"
      onclick={redo}
      disabled={!app.lyrics.canRedo}
      aria-label={t("redo")}
      title={withKeys(t("redo"), "redo")}
    >
      <Redo2 />
    </button>
    <button
      class="icon"
      onclick={() => (app.shortcutsOpen = true)}
      aria-label={t("keyboardShortcuts")}
      title={withKeys(t("keyboardShortcuts"), "help")}
    >
      <Keyboard />
    </button>
    <button
      class="icon"
      onclick={() => openSettings()}
      aria-label={t("settings")}
      title={withKeys(t("settings"), "settings")}
    >
      <Settings />
    </button>
    <button
      class="primary save"
      onclick={save}
      disabled={!canSave()}
      title={withKeys(t("saveLrc"), "save")}
    >
      <Save />
      {t("saveLrc")}
    </button>
    {#if !app.systemFrame}
      <WindowControls />
    {/if}
  </div>
</header>

<style>
  .folder {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 8px;
    height: 36px;
    font-size: 13px;
    font-weight: 600;
  }

  .folder :global(svg) {
    width: 16px;
    height: 16px;
  }

  .folder.open {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
  }

  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 16px;
    height: 60px;
    padding: 0 10px 0 16px;
    border-bottom: 1px solid var(--border);
    background: var(--background);
    user-select: none;
  }

  .song {
    display: flex;
    align-items: center;
    gap: 14px;
    min-width: 0;
    overflow: hidden;
  }

  .app-name {
    font-size: 15px;
    font-weight: 700;
  }

  .tabs {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 11px;
    background: var(--surface-2);
  }

  .tabs button {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 16px;
    border: none;
    border-radius: 9px;
    background: transparent;
    color: var(--muted);
    font-weight: 500;
  }

  .tabs button.active {
    background: var(--surface);
    color: var(--text);
    font-weight: 600;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.25);
  }

  .number {
    display: grid;
    place-items: center;
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: var(--border);
    font-size: 11px;
  }

  .active .number {
    background: var(--accent);
    color: var(--on-accent);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    align-items: center;
    gap: 8px;
  }

  .early {
    flex-shrink: 0;
    margin-left: auto;
    border-color: var(--error);
    background: none;
    color: var(--error);
    font-size: 13px;
    white-space: nowrap;
  }

  .actions button {
    height: 34px;
    border-radius: var(--radius);
  }

  .save {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 0 12px;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 34px;
    padding: 0;
  }

  .save :global(svg),
  .icon :global(svg) {
    width: 16px;
    height: 16px;
  }
</style>
