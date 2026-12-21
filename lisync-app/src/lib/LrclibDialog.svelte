<script lang="ts">
  import { untrack } from "svelte";
  import { LoaderCircle, Search, X } from "@lucide/svelte";
  import { app, searchLrclib, useFoundLyrics, type Found } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";
  import Segmented from "#lib/Segmented.svelte";

  type Kind = "plain" | "synced";
  type SearchState =
    | { kind: "idle" }
    | { kind: "searching" }
    | { kind: "found"; results: Found[] }
    | { kind: "failed"; message: string };

  let dialog: HTMLDialogElement | undefined = $state();
  let titleInput: HTMLInputElement | undefined = $state();
  let title = $state("");
  let artist = $state("");
  let search = $state.raw<SearchState>({ kind: "idle" });
  let chosen = $state.raw<Found | null>(null);
  let kind = $state<Kind>("plain");
  let searches = 0;

  const showSynced = $derived(kind === "synced" && chosen?.synced != null);
  const shownText = $derived((showSynced ? chosen?.synced : chosen?.plain) ?? "");
  const lineCount = $derived(
    (chosen?.plain ?? "").split("\n").filter((line) => line.trim() !== "").length,
  );

  // `length` is "mm:ss.hh"
  const songLength = $derived.by(() => {
    if (app.length === null) {
      return null;
    }
    const [minutes, seconds] = app.length.split(":").map(Number);
    return minutesText(minutes * 60 + seconds);
  });

  $effect(() => {
    if (app.lrclibOpen && !dialog?.open) {
      dialog?.showModal();
      titleInput?.focus();
      untrack(start);
    } else if (!app.lrclibOpen && dialog?.open) {
      dialog.close();
    }
  });

  function start() {
    title = app.lyrics.details.title || app.title || "";
    artist = app.lyrics.details.artist || app.artist || "";
    search = { kind: "idle" };
    chosen = null;
    if (title.trim() !== "") {
      void find();
    }
  }

  async function find() {
    if (title.trim() === "") {
      return;
    }
    searches += 1;
    const id = searches;
    search = { kind: "searching" };
    chosen = null;
    try {
      const results = await searchLrclib(title.trim(), artist.trim());
      // A slower, older search must not replace a newer one
      if (id === searches) {
        search = { kind: "found", results };
        chosen = results[0] ?? null;
      }
    } catch (error) {
      if (id === searches) {
        search = {
          kind: "failed",
          message: error instanceof Error ? error.message : String(error),
        };
      }
    }
  }

  function findTitleOnly() {
    artist = "";
    void find();
  }

  function minutesText(seconds: number) {
    const whole = Math.round(seconds);
    return `${Math.floor(whole / 60)}:${String(whole % 60).padStart(2, "0")}`;
  }

  function differenceText(difference: number) {
    const rounded = Math.round(difference);
    const sign = rounded > 0 ? "+" : "−";
    const size = Math.abs(rounded);
    return size < 60 ? `${sign}${size} s` : `${sign}${minutesText(size)}`;
  }

  function startsFarOnes(results: Found[], index: number) {
    return index > 0 && results[index - 1].sameLength && !results[index].sameLength;
  }
</script>

<dialog bind:this={dialog} aria-label={t("lrclibTitle")} onclose={() => (app.lrclibOpen = false)}>
  <header>
    <h2>{t("lrclibTitle")}</h2>
    <form method="dialog">
      <button class="icon" aria-label={t("closeLrclib")} title={t("close")}>
        <X size={18} />
      </button>
    </form>
  </header>

  <form
    class="query"
    onsubmit={(event) => {
      event.preventDefault();
      void find();
    }}
  >
    <label>
      {t("title")}
      <input bind:this={titleInput} bind:value={title} />
    </label>
    <label>
      {t("artist")}
      <input bind:value={artist} />
    </label>
    <button class="primary search" disabled={title.trim() === ""}>
      <Search size={15} />
      {t("search")}
    </button>
  </form>

  <div class="body">
    {#if search.kind === "idle"}
      <p class="state">{t("typeTitle")}</p>
    {:else if search.kind === "searching"}
      <p class="state">
        <LoaderCircle size={22} class="spin" />
        {t("searchingLrclib")}
      </p>
    {:else if search.kind === "failed"}
      <div class="state">
        <h3>{t("lrclibFailed")}</h3>
        <p class="error">{search.message}</p>
        <p>{t("restKeepsWorking")}</p>
        <button onclick={find}>{t("tryAgain")}</button>
      </div>
    {:else if search.results.length === 0}
      <div class="state">
        <h3>{t("nothingFound")}</h3>
        <p>{t("nothingFoundHint")}</p>
        {#if artist.trim() !== ""}
          <button onclick={findTitleOnly}>{t("searchTitleOnly")}</button>
        {/if}
      </div>
    {:else}
      {@const results = search.results}
      <div class="results">
        <span class="note">
          {t("resultCount", { count: results.length })}
          {#if songLength !== null}
            · {t("songIsLong", { length: songLength })}
          {/if}
        </span>
        {#each results as found, index (found.id)}
          {#if startsFarOnes(results, index)}
            <hr />
          {/if}
          <button
            class="result"
            class:chosen={found === chosen}
            aria-pressed={found === chosen}
            onclick={() => (chosen = found)}
          >
            <span class="line">
              <b class:faint={found.instrumental}>{found.title}</b>
              {#if found.seconds !== null}
                <span class="time">
                  {minutesText(found.seconds)}
                  {#if found.difference !== null && Math.round(found.difference) !== 0}
                    <span class:near={found.sameLength} class:far={!found.sameLength}>
                      {differenceText(found.difference)}
                    </span>
                  {/if}
                </span>
              {/if}
            </span>
            <span class="note">
              {found.artist}{#if found.album !== ""}&nbsp;· {found.album}{/if}
            </span>
            <span class="chips">
              {#if found.sameLength}
                <span class="chip near">{t("sameLength")}</span>
              {/if}
              {#if found.synced !== null}
                <span class="chip">{t("syncedLyrics")}</span>
              {/if}
              {#if found.plain !== null}
                <span class="chip">{t("plainLyrics")}</span>
              {/if}
              {#if found.instrumental}
                <span class="chip">{t("instrumental")}</span>
              {/if}
            </span>
          </button>
        {/each}
      </div>
      <div class="preview">
        <div class="preview-bar">
          <span class="note">{t("preview")}</span>
          {#if chosen?.synced != null}
            <Segmented
              label={t("previewKind")}
              options={[
                { value: "plain", label: t("plainLyrics") },
                { value: "synced", label: t("syncedLyrics") },
              ]}
              value={showSynced ? "synced" : "plain"}
              onchange={(value: Kind) => (kind = value)}
            />
          {/if}
        </div>
        {#if chosen?.plain == null}
          <p class="text empty">{t("instrumentalNoLyrics")}</p>
        {:else}
          <pre class="text" class:mono={showSynced}>{shownText}</pre>
          <p class="note">{t("lineCount", { count: lineCount })} · {t("fromLrclib")}</p>
        {/if}
      </div>
    {/if}
  </div>

  <footer>
    <span class="note">{t("replacesLyrics")}</span>
    <button
      disabled={chosen?.synced == null}
      onclick={() => chosen?.synced && useFoundLyrics(chosen.synced, true)}
    >
      {t("useSynced")}
    </button>
    <button
      class="primary"
      disabled={chosen?.plain == null}
      onclick={() => chosen?.plain && useFoundLyrics(chosen.plain, false)}
    >
      {t("useLyrics")}
    </button>
  </footer>
</dialog>

<style>
  dialog {
    width: min(880px, 92vw);
    height: min(700px, 90vh);
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
  }

  dialog[open] {
    display: flex;
    flex-direction: column;
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px 14px 22px;
    border-bottom: 1px solid var(--border);
  }

  h2 {
    margin: 0;
    font-size: 17px;
  }

  .icon {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
    border-color: transparent;
    background: transparent;
  }

  .query {
    display: flex;
    align-items: flex-end;
    gap: 12px;
    padding: 14px 22px;
    border-bottom: 1px solid var(--border);
  }

  label {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 5px;
    color: var(--muted);
    font-size: 12px;
  }

  input {
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    color: var(--text);
    font: inherit;
    font-size: 14px;
  }

  input:focus {
    border-color: var(--accent);
    outline: none;
  }

  .search {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 32px;
  }

  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }

  .state {
    display: flex;
    flex: 1;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 10px;
    margin: 0;
    padding: 24px;
    color: var(--muted);
    text-align: center;
  }

  .state h3 {
    margin: 0;
    color: var(--text);
    font-size: 15px;
  }

  .state p {
    max-width: 420px;
    margin: 0;
  }

  .state .error {
    color: var(--error);
  }

  .state :global(.spin) {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  .results {
    display: flex;
    flex-direction: column;
    flex-shrink: 0;
    gap: 4px;
    width: 380px;
    padding: 10px;
    overflow-y: auto;
    border-right: 1px solid var(--border);
  }

  .results > .note {
    padding: 4px 6px 6px;
  }

  hr {
    width: calc(100% - 12px);
    margin: 4px 6px;
    border: none;
    border-top: 1px solid var(--border);
  }

  .result {
    display: flex;
    flex-direction: column;
    gap: 4px;
    padding: 10px 12px;
    border-color: transparent;
    border-radius: var(--radius-small);
    background: transparent;
    text-align: left;
    white-space: normal;
  }

  .result.chosen {
    border-color: var(--accent);
    background: var(--accent-soft);
  }

  .line {
    display: flex;
    align-items: baseline;
    gap: 8px;
  }

  .line b {
    flex: 1;
    font-weight: 600;
  }

  .faint {
    color: var(--muted);
  }

  .time {
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .near {
    border-color: var(--accent);
    color: var(--accent);
  }

  .far {
    color: var(--edited);
  }

  .note {
    color: var(--muted);
    font-size: 12px;
  }

  .chips {
    display: flex;
    gap: 6px;
  }

  .chip {
    padding: 1px 5px;
    border: 1px solid var(--muted);
    border-radius: 4px;
    color: var(--muted);
    font-family: var(--font-mono);
    font-size: 10px;
    font-weight: 600;
    letter-spacing: 0.03em;
    text-transform: uppercase;
  }

  .chip.near {
    border-color: var(--accent);
    color: var(--accent);
  }

  .preview {
    display: flex;
    flex: 1;
    flex-direction: column;
    gap: 8px;
    min-width: 0;
    padding: 12px 18px;
  }

  .preview-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    min-height: 38px;
  }

  .text {
    flex: 1;
    min-height: 0;
    margin: 0;
    padding: 14px 16px;
    overflow-y: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    font-family: var(--font-ui);
    font-size: 14px;
    line-height: 1.75;
    white-space: pre-wrap;
  }

  .text.mono {
    font-family: var(--font-mono);
    font-size: 13px;
  }

  .text.empty {
    color: var(--muted);
  }

  footer {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 14px 22px;
    border-top: 1px solid var(--border);
  }

  footer .note {
    flex: 1;
  }
</style>
