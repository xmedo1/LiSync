<script lang="ts">
  import {
    ChevronDown,
    ChevronRight,
    Circle,
    CircleCheck,
    CirclePlay,
    Contrast,
    Folder as FolderIcon,
    Search,
    X,
  } from "@lucide/svelte";
  import { tick } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { SvelteSet } from "svelte/reactivity";
  import Keys from "#lib/Keys.svelte";
  import Segmented from "#lib/Segmented.svelte";
  import {
    app,
    call,
    library,
    openFolder,
    openFolderSong,
    type Folder,
    type FolderSong,
  } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";
  import { keysOf, keysOfEvent } from "#lib/shortcuts.js";

  type Filter = "toDo" | "all";

  let filter = $state<Filter>("all");
  let query = $state("");
  let top = $state(0);
  let tree = $state<HTMLElement>();
  let search = $state<HTMLInputElement>();
  const expanded = new SvelteSet<string>();

  const root = $derived(library.folder);
  const filters = $derived<{ value: Filter; label: string }[]>(
    root
      ? [
          { value: "toDo", label: `${t("toDo")} ${root.total - root.done}` },
          { value: "all", label: `${t("all")} ${root.total}` },
        ]
      : [],
  );
  const searching = $derived(query.trim() !== "");
  const shown = $derived(root ? visible(root, query.trim().toLowerCase(), false) : null);

  $effect(() => {
    if (app.folderOpen) {
      top = document.querySelector("main > header")?.getBoundingClientRect().bottom ?? 0;
      expandToSong();
      void tick().then(focusSong);
    }
  });

  function focusSong() {
    const row =
      tree?.querySelector<HTMLElement>(".current") ?? tree?.querySelector<HTMLElement>(".row");
    (row ?? search)?.focus();
  }

  function rowsInTree(): HTMLElement[] {
    return [...(tree?.querySelectorAll<HTMLElement>(".row") ?? [])];
  }

  function moveFocus(step: number) {
    const rows = rowsInTree();
    const index = rows.findIndex((row) => row === document.activeElement);
    const next = index === -1 ? (step > 0 ? 0 : rows.length - 1) : index + step;
    rows[Math.max(0, Math.min(next, rows.length - 1))]?.focus();
  }

  function openOrClose(right: boolean) {
    const row = document.activeElement;
    if (!(row instanceof HTMLElement) || !row.classList.contains("row")) {
      return;
    }
    const path = row.dataset.path ?? "";
    const isOpen = row.getAttribute("aria-expanded") === "true";
    if (row.classList.contains("folder") && right !== isOpen && !searching) {
      toggle(path);
    } else if (right && isOpen) {
      moveFocus(1);
    } else if (!right) {
      const parent = rowsInTree().find((other) => other.dataset.path === row.dataset.parent);
      parent?.focus();
    }
  }

  function contains(folder: Folder, path: string): boolean {
    const separator = path[folder.path.length];
    return path.startsWith(folder.path) && (separator === "/" || separator === "\\");
  }

  function expandToSong() {
    let folder = root;
    while (folder) {
      const inside = folder.folders.find((sub) => contains(sub, app.songPath));
      if (inside) {
        expanded.add(inside.path);
      }
      folder = inside ?? null;
    }
  }

  function visible(folder: Folder, search: string, folderMatched: boolean): Folder | null {
    const matched = folderMatched || (search !== "" && folder.name.toLowerCase().includes(search));
    const songs = folder.songs.filter(
      (song) =>
        (filter === "all" || song.status.kind !== "done") &&
        (search === "" || matched || song.name.toLowerCase().includes(search)),
    );
    const folders = folder.folders
      .map((sub) => visible(sub, search, matched))
      .filter((sub) => sub !== null);
    if (songs.length === 0 && folders.length === 0) {
      return null;
    }
    return { ...folder, folders, songs };
  }

  function toggle(path: string) {
    if (expanded.has(path)) {
      expanded.delete(path);
    } else {
      expanded.add(path);
    }
  }

  function setFilter(value: Filter) {
    filter = value;
  }

  function close() {
    app.folderOpen = false;
  }

  function statusLabel(song: FolderSong): string {
    if (song.path === app.songPath) {
      return t("songOpenNow");
    }
    switch (song.status.kind) {
      case "done":
        return t("songSynced");
      case "partly":
        return t("songPartlySynced");
      case "noLyrics":
        return t("songNoLrc");
    }
  }

  function onKeyDown(event: KeyboardEvent) {
    if (!app.folderOpen || event.defaultPrevented) {
      return;
    }
    event.stopImmediatePropagation();
    const keys = keysOfEvent(event);
    const inSearch = event.target === search;
    if (event.key === "Escape" || (keys !== null && keys === keysOf("folder"))) {
      event.preventDefault();
      close();
    } else if (keys !== null && keys === keysOf("playPause") && !inSearch) {
      event.preventDefault();
      void call("toggle_pause");
    } else if (event.key === "ArrowDown" && inSearch) {
      event.preventDefault();
      tree?.querySelector<HTMLElement>(".song")?.focus();
    } else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
      event.preventDefault();
      moveFocus(event.key === "ArrowDown" ? 1 : -1);
    } else if ((event.key === "ArrowLeft" || event.key === "ArrowRight") && !inSearch) {
      event.preventDefault();
      openOrClose(event.key === "ArrowRight");
    } else if (!inSearch && event.key.length === 1 && !event.ctrlKey && !event.altKey) {
      search?.focus();
    }
  }
</script>

{#snippet rows(folder: Folder, depth: number)}
  {#each folder.folders as sub (sub.path)}
    {@const open = searching || expanded.has(sub.path)}
    <button
      class="row folder"
      data-path={sub.path}
      data-parent={folder.path}
      style:padding-left="{12 + depth * 18}px"
      aria-expanded={open}
      onclick={() => toggle(sub.path)}
    >
      {#if open}
        <ChevronDown size={14} />
      {:else}
        <ChevronRight size={14} />
      {/if}
      <span class="folder-icon" class:open><FolderIcon size={15} /></span>
      <span class="name">{sub.name}</span>
      <span class="count">{sub.done}/{sub.total}</span>
    </button>
    {#if open}
      {@render rows(sub, depth + 1)}
    {/if}
  {/each}
  {#each folder.songs as song (song.path)}
    {@const current = song.path === app.songPath}
    <button
      class="row song"
      data-path={song.path}
      data-parent={folder.path}
      class:current
      class:done={song.status.kind === "done"}
      style:padding-left="{12 + depth * 18}px"
      title={song.path}
      onclick={() => void openFolderSong(song.path)}
    >
      <span class="status {song.status.kind}" role="img" aria-label={statusLabel(song)}>
        {#if current}
          <CirclePlay size={15} />
        {:else if song.status.kind === "done"}
          <CircleCheck size={15} />
        {:else if song.status.kind === "partly"}
          <Contrast size={15} />
        {:else}
          <Circle size={15} />
        {/if}
      </span>
      <span class="name">{song.name}</span>
      {#if song.lrc}
        <span class="chip" title={t("lrcNextToSong")}>LRC</span>
      {/if}
      {#if song.txt}
        <span class="chip txt" title={t("txtNextToSong")}>TXT</span>
      {/if}
      {#if song.status.kind === "partly"}
        <span class="count partly">{song.status.synced}/{song.status.total}</span>
      {/if}
    </button>
  {/each}
{/snippet}

<svelte:window onkeydown={onKeyDown} />

{#if app.folderOpen}
  <div class="layer" style:top="{top}px">
    <button
      class="dim"
      tabindex="-1"
      aria-label={t("closeFolderPanel")}
      onclick={close}
      transition:fade={{ duration: 150 }}
    ></button>
    <div
      class="drawer"
      role="dialog"
      aria-label={t("folderPanel")}
      transition:fly={{ x: -380, duration: 200, opacity: 1 }}
    >
      {#if root}
        <header>
          <div class="title">
            <h2>{root.name}</h2>
            <span class="path" title={root.path}>
              {root.path} · {t("songCount", { count: root.total })}
            </span>
          </div>
          <button onclick={() => void openFolder()}>{t("changeFolder")}</button>
          <button
            class="icon"
            aria-label={t("closeFolderPanel")}
            title={t("close")}
            onclick={close}
          >
            <X size={16} />
          </button>
        </header>
        {#if root.total === 0}
          <p class="empty">{t("noSongsInFolder")}</p>
        {:else}
          <div class="tools">
            <Segmented
              label={t("folderFilter")}
              options={filters}
              value={filter}
              onchange={setFilter}
            />
            <label class="search">
              <Search size={14} />
              <input
                type="text"
                bind:this={search}
                bind:value={query}
                placeholder={t("searchSongs")}
              />
            </label>
          </div>
          <div class="tree" bind:this={tree}>
            {#if shown}
              {@render rows(shown, 0)}
            {:else}
              <p class="empty">{t("noMatchingSongs")}</p>
            {/if}
          </div>
          <footer>
            <div class="footer-line">
              <span>{t("songsDone", { done: root.done, total: root.total })}</span>
              <span class="keys"><Keys action="folder" /> {t("showOrHide")}</span>
            </div>
            <div class="bar"><div style:width="{(root.done / root.total) * 100}%"></div></div>
          </footer>
        {/if}
      {:else}
        <header>
          <div class="title"><h2>{t("folderPanel")}</h2></div>
          <button
            class="icon"
            aria-label={t("closeFolderPanel")}
            title={t("close")}
            onclick={close}
          >
            <X size={16} />
          </button>
        </header>
        <div class="no-folder">
          <span class="big-icon"><FolderIcon size={28} /></span>
          <h3>{t("noFolderOpen")}</h3>
          <p>{t("noFolderHint")}</p>
          <button class="primary" onclick={() => void openFolder()}>{t("chooseFolder")}</button>
          <span class="hint">{t("dropFolderHint")}</span>
        </div>
      {/if}
    </div>
  </div>
{/if}

<style>
  .layer {
    position: fixed;
    right: 0;
    bottom: 0;
    left: 0;
    z-index: 1;
  }

  .dim {
    position: absolute;
    inset: 0;
    width: 100%;
    padding: 0;
    border: 0;
    border-radius: 0;
    background: rgb(0 0 0 / 0.55);
  }

  .drawer {
    position: absolute;
    top: 0;
    bottom: 0;
    left: 0;
    display: flex;
    flex-direction: column;
    gap: 12px;
    box-sizing: border-box;
    width: min(380px, 90vw);
    padding: 14px 10px;
    border-right: 1px solid var(--border);
    background: var(--surface);
    box-shadow: 12px 0 40px rgb(0 0 0 / 0.35);
  }

  header {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 4px;
  }

  .title {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
  }

  h2 {
    margin: 0;
    font-size: 16px;
  }

  .path {
    overflow: hidden;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 11px;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
  }

  .tools {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 0 4px;
  }

  .search {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 6px;
    min-width: 0;
    height: 30px;
    padding: 0 8px;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    color: var(--faint);
  }

  .search input {
    flex: 1;
    min-width: 0;
    padding: 0;
    border: 0;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 12px;
  }

  .tree {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 1px;
    overflow-y: auto;
  }

  .row {
    display: flex;
    flex-shrink: 0;
    align-items: center;
    gap: 8px;
    height: 32px;
    padding-right: 10px;
    border: 0;
    border-radius: var(--radius-small);
    background: transparent;
    color: var(--text);
    font-size: 13px;
    text-align: left;
  }

  .row:hover {
    background: var(--surface-2);
  }

  .folder {
    color: var(--muted);
  }

  .folder .name {
    color: var(--text);
    font-weight: 600;
  }

  .folder-icon {
    display: flex;
  }

  .folder-icon.open {
    color: var(--accent);
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .song.done .name {
    color: var(--muted);
  }

  .song.current {
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 1px var(--accent);
  }

  .song.current .name {
    color: var(--accent);
    font-weight: 600;
  }

  .status {
    display: flex;
    color: var(--faint);
  }

  .status.done,
  .current .status {
    color: var(--accent);
  }

  .status.partly {
    color: var(--edited);
  }

  .count {
    color: var(--faint);
    font-family: var(--font-mono);
    font-size: 11px;
  }

  .count.partly {
    color: var(--edited);
  }

  .chip {
    padding: 1px 5px;
    border: 1px solid var(--window-border);
    border-radius: 4px;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.03em;
  }

  .chip.txt {
    border-color: var(--accent);
    color: var(--accent);
  }

  footer {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 10px 4px 0;
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
  }

  .footer-line {
    display: flex;
    justify-content: space-between;
    gap: 8px;
  }

  .keys {
    display: flex;
    align-items: center;
    gap: 4px;
    color: var(--faint);
  }

  .bar {
    height: 4px;
    border-radius: 2px;
    background: var(--surface-2);
  }

  .bar div {
    height: 4px;
    border-radius: 2px;
    background: var(--accent);
  }

  .empty {
    margin: 24px 8px;
    color: var(--muted);
    font-size: 13px;
    text-align: center;
  }

  .no-folder {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 12px;
    padding: 0 20px;
    text-align: center;
  }

  .big-icon {
    display: grid;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 32px;
    background: var(--accent-soft);
    color: var(--accent);
  }

  h3 {
    margin: 0;
    font-size: 17px;
  }

  .no-folder p {
    margin: 0;
    color: var(--muted);
    font-size: 13px;
    line-height: 1.5;
  }

  .hint {
    color: var(--faint);
    font-size: 12px;
  }
</style>
