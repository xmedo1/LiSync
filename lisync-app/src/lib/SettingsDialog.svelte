<script lang="ts">
  import { Check, ChevronDown, RotateCcw, X } from "@lucide/svelte";
  import { getVersion } from "@tauri-apps/api/app";
  import Logo from "#lib/Logo.svelte";
  import Segmented from "#lib/Segmented.svelte";
  import Stepper from "#lib/Stepper.svelte";
  import Toggle from "#lib/Toggle.svelte";
  import {
    app,
    applyLanguage,
    checkUpdateNow,
    openLink,
    previewLrcHeader,
    resetSettings,
    saveSettings,
    setBreaks,
    setTextSize,
    settings,
    type Accent,
    type HeaderTags,
    type Release,
    type SaveLocation,
    type SettingsSection,
    type TextSize,
    type Theme,
    type TitleBar,
    type WaveformLook,
  } from "#lib/app.svelte.js";
  import { LANGUAGES, t, type Key } from "#lib/i18n/index.svelte.js";
  import {
    defaultKeysOf,
    GROUPS,
    isReserved,
    keyLabels,
    keysOf,
    keysOfEvent,
    keysText,
    labelOf,
    resetShortcuts,
    setShortcut,
    type Action,
  } from "#lib/shortcuts.js";

  let dialog: HTMLDialogElement | undefined = $state();
  let confirmingReset = $state(false);

  const sections: { id: SettingsSection; label: Key }[] = [
    { id: "general", label: "sectionGeneral" },
    { id: "appearance", label: "sectionAppearance" },
    { id: "lrc", label: "sectionLrc" },
    { id: "sync", label: "sectionSync" },
    { id: "shortcuts", label: "sectionShortcuts" },
    { id: "about", label: "sectionAbout" },
  ];

  const languages = $derived([
    { value: "system", label: t("system") },
    ...LANGUAGES.map((language) => ({ value: language.code, label: language.name })),
  ]);

  const themes = $derived<{ value: Theme; label: string }[]>([
    { value: "system", label: t("system") },
    { value: "light", label: t("light") },
    { value: "dark", label: t("dark") },
  ]);

  const accents: { value: Accent; label: Key }[] = [
    { value: "green", label: "green" },
    { value: "blue", label: "blue" },
    { value: "violet", label: "violet" },
    { value: "orange", label: "orange" },
    { value: "rose", label: "rose" },
  ];

  const textSizes = $derived<{ value: TextSize; label: string }[]>([
    { value: "small", label: t("small") },
    { value: "normal", label: t("normal") },
    { value: "large", label: t("large") },
  ]);

  const waveforms = $derived<{ value: WaveformLook; label: string }[]>([
    { value: "bars", label: t("bars") },
    { value: "peaks", label: t("peaks") },
    { value: "smooth", label: t("smooth") },
  ]);

  const titleBars = $derived<{ value: TitleBar; label: string }[]>([
    { value: "custom", label: "LiSync" },
    { value: "system", label: t("system") },
  ]);

  const tags: { key: keyof HeaderTags; label: Key; code: string }[] = [
    { key: "title", label: "title", code: "[ti]" },
    { key: "artist", label: "artist", code: "[ar]" },
    { key: "album", label: "album", code: "[al]" },
    { key: "lyricist", label: "lyricist", code: "[au]" },
    { key: "syncedBy", label: "syncedBy", code: "[by]" },
    { key: "length", label: "length", code: "[length]" },
    { key: "program", label: "madeWithLiSync", code: "[re] [ve]" },
  ];

  const saveLocations = $derived<{ value: SaveLocation; label: string }[]>([
    { value: "nextToSong", label: t("nextToSong") },
    { value: "askEveryTime", label: t("askEveryTime") },
  ]);

  let preview = $state("");
  let previewRequest = 0;
  let newSeparator = $state("");

  const titleBarWaits = $derived((settings.titleBar === "system") !== app.systemFrame);

  $effect(() => {
    if (app.settingsOpen && !dialog?.open) {
      dialog?.showModal();
    } else if (!app.settingsOpen && dialog?.open) {
      dialog.close();
    }
  });

  $effect(() => {
    if (!app.settingsOpen || app.settingsSection !== "lrc") {
      return;
    }
    const tags = $state.snapshot(settings.headerTags);
    const sample = {
      title: t("sampleTitle"),
      artist: [t("sampleMainArtist"), t("sampleGuestArtist")].join(settings.artists.joinWith),
      album: t("album"),
      lyricist: t("sampleSongwriter"),
      syncedBy: settings.syncedBy || t("yourName"),
    };
    void app.song;
    void $state.snapshot(app.lyrics.details);
    const request = ++previewRequest;
    void previewLrcHeader(tags, sample).then((text) => {
      if (request === previewRequest && text !== undefined) {
        preview = text;
      }
    });
  });

  let recording: Action | null = $state(null);
  let shortcutNote = $state("");
  const shortcutsChanged = $derived(Object.keys(settings.shortcuts).length > 0);

  function startRecording(action: Action) {
    recording = recording === action ? null : action;
    shortcutNote = "";
  }

  function record(event: KeyboardEvent) {
    const action = recording;
    const keys = keysOfEvent(event);
    if (action === null || keys === null) {
      return;
    }
    event.preventDefault();
    if (keys === "Escape") {
      recording = null;
      return;
    }
    if (isReserved(keys)) {
      shortcutNote = t("reservedKeys", { keys: keyLabels(keys).join("+") });
      return;
    }
    recording = null;
    giveKeys(action, keys);
  }

  function giveKeys(action: Action, keys: string) {
    const takenFrom = setShortcut(action, keys);
    shortcutNote =
      takenFrom === null
        ? ""
        : t("keysTaken", { keys: keyLabels(keys).join("+"), action: labelOf(takenFrom) });
  }

  function resetAllShortcuts() {
    recording = null;
    shortcutNote = "";
    resetShortcuts();
  }

  function closed() {
    app.settingsOpen = false;
    confirmingReset = false;
    recording = null;
    shortcutNote = "";
  }

  function clickedBackdrop(event: MouseEvent) {
    if (event.target === dialog) {
      app.settingsOpen = false;
    }
  }

  async function reset() {
    if (!confirmingReset) {
      confirmingReset = true;
      return;
    }
    confirmingReset = false;
    await resetSettings();
  }

  function chooseLanguage(code: string) {
    settings.language = code;
    applyLanguage();
    void saveSettings();
  }

  function setRememberVolume(remember: boolean) {
    settings.rememberVolume = remember;
    void saveSettings();
  }

  let version = $state("");
  void getVersion().then((value) => (version = value));

  let update = $state<Release | null | undefined>(undefined);
  let checking = $state(false);
  let checkFailed = $state("");

  async function checkNow() {
    checking = true;
    checkFailed = "";
    try {
      update = await checkUpdateNow();
    } catch (error) {
      checkFailed = error instanceof Error ? error.message : String(error);
    }
    checking = false;
  }

  function updateHint(): string {
    if (checkFailed) {
      return checkFailed;
    }
    if (update === undefined) {
      return t("checkNowHint");
    }
    if (update === null) {
      return t("upToDate");
    }
    return t("updateAvailable", { version: update.version });
  }

  function setCheckForUpdates(check: boolean) {
    settings.checkForUpdates = check;
    void saveSettings();
  }

  function setReopenLastSong(reopen: boolean) {
    settings.reopenLastSong = reopen;
    void saveSettings();
  }

  function setTag(key: keyof HeaderTags, on: boolean) {
    settings.headerTags[key] = on;
    void saveSettings();
  }

  function setSyncedBy(name: string) {
    settings.syncedBy = name;
    void saveSettings();
  }

  function addSeparator() {
    if (newSeparator !== "" && !settings.artists.separators.includes(newSeparator)) {
      settings.artists.separators.push(newSeparator);
      void saveSettings();
    }
    newSeparator = "";
  }

  function removeSeparator(separator: string) {
    settings.artists.separators = settings.artists.separators.filter((item) => item !== separator);
    void saveSettings();
  }

  function setJoinWith(text: string) {
    settings.artists.joinWith = text;
    void saveSettings();
  }

  function setSaveLocation(location: SaveLocation) {
    settings.saveLocation = location;
    void saveSettings();
  }

  function setAskBeforeReplacing(ask: boolean) {
    settings.askBeforeReplacing = ask;
    void saveSettings();
  }

  function setReaction(ms: number) {
    settings.sync.reactionMs = ms;
    void saveSettings();
  }

  function setSeekStep(ms: number) {
    settings.sync.seekMs = ms;
    void saveSettings();
  }

  function setNudgeStep(ms: number) {
    settings.sync.nudgeMs = ms;
    void saveSettings();
  }

  function setTheme(theme: Theme) {
    settings.theme = theme;
    void saveSettings();
  }

  function setAccent(accent: Accent) {
    settings.accent = accent;
    void saveSettings();
  }

  function setWaveform(look: WaveformLook) {
    settings.waveform = look;
    void saveSettings();
  }

  function setTitleBar(titleBar: TitleBar) {
    settings.titleBar = titleBar;
    void saveSettings();
  }
</script>

{#snippet heading(name: string, hint?: string)}
  <div class="heading">
    <span class="name">{name}</span>
    {#if hint}
      <span class="hint">{hint}</span>
    {/if}
  </div>
{/snippet}

<dialog bind:this={dialog} aria-label={t("settings")} onclose={closed} onclick={clickedBackdrop}>
  <div class="box">
    <header>
      <h2>{t("settings")}</h2>
      <form method="dialog">
        <button class="icon" aria-label={t("closeSettings")} title={t("close")}>
          <X size={18} />
        </button>
      </form>
    </header>

    <div class="body">
      <nav aria-label={t("settingsSections")}>
        {#each sections as section (section.id)}
          <button
            class:active={app.settingsSection === section.id}
            aria-current={app.settingsSection === section.id ? "page" : undefined}
            onclick={() => (app.settingsSection = section.id)}
          >
            <span class="dot"></span>
            {t(section.label)}
          </button>
        {/each}
      </nav>

      <div class="content">
        {#if app.settingsSection === "general"}
          <div class="row">
            {@render heading(t("language"), t("languageHint"))}
            <div class="select">
              <select
                class="field"
                aria-label={t("language")}
                value={settings.language}
                onchange={(event) => chooseLanguage(event.currentTarget.value)}
              >
                {#each languages as language (language.value)}
                  <option value={language.value}>{language.label}</option>
                {/each}
              </select>
              <ChevronDown size={16} />
            </div>
          </div>

          <div class="row inline">
            {@render heading(t("rememberVolume"), t("rememberVolumeHint"))}
            <Toggle
              label={t("rememberVolume")}
              checked={settings.rememberVolume}
              onchange={setRememberVolume}
            />
          </div>

          <div class="row inline">
            {@render heading(t("reopenLastSong"), t("reopenLastSongHint"))}
            <Toggle
              label={t("reopenLastSong")}
              checked={settings.reopenLastSong}
              onchange={setReopenLastSong}
            />
          </div>

          <div class="row inline danger-zone">
            {@render heading(t("resetAll"), t("resetAllHint"))}
            <button class="danger" onclick={reset} onblur={() => (confirmingReset = false)}>
              {confirmingReset ? t("resetConfirm") : t("reset")}
            </button>
          </div>
        {:else if app.settingsSection === "appearance"}
          <div class="row">
            {@render heading(t("theme"), t("themeHint"))}
            <Segmented
              label={t("theme")}
              options={themes}
              value={settings.theme}
              onchange={setTheme}
            />
          </div>

          <div class="row">
            {@render heading(t("accent"), t("accentHint"))}
            <div class="swatches" role="radiogroup" aria-label={t("accent")}>
              {#each accents as accent (accent.value)}
                <button
                  class="swatch"
                  data-accent={accent.value}
                  role="radio"
                  aria-checked={settings.accent === accent.value}
                  aria-label={t(accent.label)}
                  title={t(accent.label)}
                  onclick={() => setAccent(accent.value)}
                >
                  {#if settings.accent === accent.value}
                    <Check size={14} />
                  {/if}
                </button>
              {/each}
            </div>
          </div>

          <div class="row">
            {@render heading(t("textSize"), t("textSizeHint"))}
            <Segmented
              label={t("textSize")}
              options={textSizes}
              value={settings.textSize}
              onchange={setTextSize}
            />
          </div>

          <div class="row">
            {@render heading(t("waveform"), t("waveformLookHint"))}
            <Segmented
              label={t("waveform")}
              options={waveforms}
              value={settings.waveform}
              onchange={setWaveform}
            />
          </div>

          <div class="row">
            {@render heading(t("titleBar"), t("titleBarHint"))}
            <Segmented
              label={t("titleBar")}
              options={titleBars}
              value={settings.titleBar}
              onchange={setTitleBar}
            />
          </div>
          {#if titleBarWaits}
            <p class="note" role="status">{t("titleBarNextStart")}</p>
          {/if}
        {:else if app.settingsSection === "lrc"}
          <div class="row inline">
            {@render heading(t("songTags"), t("songTagsHint"))}
            <Toggle
              label={t("songTags")}
              checked={settings.headerTags.enabled}
              onchange={(on: boolean) => setTag("enabled", on)}
            />
          </div>

          <div class="tags" class:off={!settings.headerTags.enabled}>
            <div class="checklist">
              {#each tags as tag (tag.key)}
                <label>
                  <input
                    type="checkbox"
                    checked={settings.headerTags[tag.key]}
                    disabled={!settings.headerTags.enabled}
                    onchange={(event) => setTag(tag.key, event.currentTarget.checked)}
                  />
                  <span>{t(tag.label)}</span>
                  <code>{tag.code}</code>
                </label>
              {/each}
            </div>
            <div class="preview">
              <span class="hint">{app.song ? t("previewWithSong") : t("preview")}</span>
              <pre>{#if preview}{preview}{:else}<span class="faint">{t("noHeader")}</span>
                {/if}<span class="faint">[00:12.40]{t("firstLine")}</span></pre>
            </div>
          </div>

          <div class="row">
            {@render heading(t("syncedBy"), t("syncedByHint"))}
            <input
              class="field"
              spellcheck="false"
              placeholder={t("yourName")}
              value={settings.syncedBy}
              oninput={(event) => setSyncedBy(event.currentTarget.value)}
            />
          </div>

          <div class="row">
            {@render heading(t("severalArtists"), t("severalArtistsHint"))}
            <div class="artists">
              <div class="chips">
                {#each settings.artists.separators as separator (separator)}
                  <span class="chip">
                    <code>{separator}</code>
                    <button
                      aria-label={t("removeSeparator", { separator })}
                      title={t("remove")}
                      onclick={() => removeSeparator(separator)}
                    >
                      <X size={14} />
                    </button>
                  </span>
                {/each}
                <input
                  class="field small"
                  spellcheck="false"
                  placeholder={t("add")}
                  aria-label={t("addSeparator")}
                  bind:value={newSeparator}
                  onkeydown={(event) => {
                    if (event.key === "Enter") {
                      addSeparator();
                    }
                  }}
                  onblur={addSeparator}
                />
              </div>
              <label class="join">
                <span class="hint">{t("joinWith")}</span>
                <input
                  class="field small"
                  spellcheck="false"
                  value={settings.artists.joinWith}
                  oninput={(event) => setJoinWith(event.currentTarget.value)}
                />
              </label>
            </div>
          </div>

          <div class="row">
            {@render heading(t("whereToSave"))}
            <Segmented
              label={t("whereToSave")}
              options={saveLocations}
              value={settings.saveLocation}
              onchange={setSaveLocation}
            />
          </div>

          <div class="row inline">
            {@render heading(t("askBeforeReplacing"), t("askBeforeReplacingHint"))}
            <Toggle
              label={t("askBeforeReplacing")}
              checked={settings.askBeforeReplacing}
              onchange={setAskBeforeReplacing}
            />
          </div>
        {:else if app.settingsSection === "sync"}
          <div class="row">
            {@render heading(t("reactionTime"), t("reactionTimeHint"))}
            <Stepper
              label={t("reactionTime")}
              value={settings.sync.reactionMs}
              min={0}
              max={500}
              step={10}
              unit="ms"
              onchange={setReaction}
            />
          </div>

          <div class="row">
            {@render heading(t("seekStep"), t("seekStepHint"))}
            <Stepper
              label={t("seekStep")}
              value={settings.sync.seekMs}
              min={1000}
              max={30000}
              step={1000}
              unit="s"
              onchange={setSeekStep}
            />
          </div>

          <div class="row">
            {@render heading(
              t("nudgeStep"),
              t("nudgeStepHint", {
                earlier: keysText("nudgeEarlier"),
                later: keysText("nudgeLater"),
              }),
            )}
            <Stepper
              label={t("nudgeStep")}
              value={settings.sync.nudgeMs}
              min={10}
              max={1000}
              step={10}
              unit="s"
              onchange={setNudgeStep}
            />
          </div>

          <div class="row inline">
            {@render heading(
              t("breaks"),
              settings.sync.emptyLinesAreBreaks ? t("breaksOnHint") : t("breaksOffHint"),
            )}
            <Toggle
              label={t("breaks")}
              checked={settings.sync.emptyLinesAreBreaks}
              onchange={setBreaks}
            />
          </div>
        {:else if app.settingsSection === "shortcuts"}
          <div class="shortcuts-top">
            <span class="hint">{t("shortcutsHint")}</span>
            <button disabled={!shortcutsChanged} onclick={resetAllShortcuts}>
              {t("resetShortcuts")}
            </button>
          </div>
          {#if shortcutNote}
            <p class="note" role="status">{shortcutNote}</p>
          {/if}

          {#each GROUPS as group (group.label)}
            <section class="shortcut-group">
              <h3>{t(group.label)}</h3>
              {#each group.actions as action (action)}
                <div class="shortcut">
                  <span>{labelOf(action)}</span>
                  {#if keysOf(action) !== defaultKeysOf(action)}
                    {@const defaultKeys = keyLabels(defaultKeysOf(action)).join("+")}
                    {@const backTo = t("backTo", { keys: defaultKeys })}
                    <button
                      class="restore"
                      aria-label={backTo}
                      title={backTo}
                      onclick={() => giveKeys(action, defaultKeysOf(action))}
                    >
                      <RotateCcw size={14} />
                    </button>
                  {/if}
                  <button
                    class="keys"
                    class:recording={recording === action}
                    aria-label={t("shortcutFor", { action: labelOf(action) })}
                    onclick={() => startRecording(action)}
                    onkeydown={record}
                    onblur={() => {
                      if (recording === action) {
                        recording = null;
                      }
                    }}
                  >
                    {#if recording === action}
                      {t("pressKeys")}
                    {:else if keysOf(action) === ""}
                      <span class="faint">{t("none")}</span>
                    {:else}
                      {#each keyLabels(keysOf(action)) as key, index (index)}<kbd>{key}</kbd>{/each}
                    {/if}
                  </button>
                </div>
              {/each}
            </section>
          {/each}
          <p class="hint">{t("textFieldKeys")}</p>
        {:else if app.settingsSection === "about"}
          <div class="about">
            <Logo size={56} />
            <div class="heading">
              <span class="name">LiSync {version}</span>
              <span class="hint">{t("aboutText")}</span>
            </div>
            <button onclick={() => openLink("repository")}>{t("repository")}</button>
          </div>

          <div class="row inline">
            {@render heading(t("checkForUpdates"), t("checkForUpdatesHint"))}
            <Toggle
              label={t("checkForUpdates")}
              checked={settings.checkForUpdates}
              onchange={setCheckForUpdates}
            />
          </div>

          <div class="row inline" class:failed={checkFailed !== ""}>
            {@render heading(t("checkNow"), updateHint())}
            {#if update}
              <button class="primary" onclick={() => openLink("releases")}>{t("download")}</button>
            {:else}
              <button disabled={checking} onclick={() => void checkNow()}>
                {checking ? t("checking") : t("checkNow")}
              </button>
            {/if}
          </div>
        {/if}
      </div>
    </div>

    <footer>
      <span class="saved">
        <Check size={14} />
        {t("savedRightAway")}
      </span>
      <form method="dialog">
        <button class="primary">{t("done")}</button>
      </form>
    </footer>
  </div>
</dialog>

<style>
  dialog {
    width: min(880px, calc(100vw - 48px));
    height: min(640px, calc(100vh - 48px));
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  .box {
    display: flex;
    flex-direction: column;
    height: 100%;
  }

  header,
  footer {
    flex: none;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px 14px 24px;
  }

  header {
    border-bottom: 1px solid var(--border);
  }

  footer {
    border-top: 1px solid var(--border);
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

  .body {
    flex: 1;
    min-height: 0;
    display: flex;
  }

  nav {
    flex: none;
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 196px;
    padding: 12px;
    box-sizing: border-box;
    border-right: 1px solid var(--border);
    background: var(--background);
  }

  nav button {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 12px;
    border: none;
    background: transparent;
    color: var(--muted);
    text-align: left;
  }

  nav button.active {
    background: var(--surface);
    color: var(--text);
    font-weight: 600;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.2);
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
  }

  nav button.active .dot {
    background: var(--accent);
  }

  .content {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 24px;
    overflow-y: auto;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(160px, 220px) max-content;
    align-items: center;
    gap: 16px;
  }

  .row.inline {
    display: flex;
  }

  .about {
    display: flex;
    align-items: center;
    gap: 16px;
  }

  .about .heading {
    flex: 1;
  }

  .failed .hint {
    color: var(--error);
  }

  .row.inline .heading {
    flex: 1;
  }

  .heading {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .name {
    font-weight: 600;
  }

  .hint {
    color: var(--muted);
    font-size: 12px;
  }

  .danger-zone {
    padding-top: 18px;
    border-top: 1px solid var(--border);
  }

  button.danger {
    flex: none;
    border-color: var(--error);
    background: transparent;
    color: var(--error);
    font-weight: 600;
  }

  button.danger:hover {
    background: var(--surface-2);
  }

  .swatches {
    display: flex;
    gap: 8px;
  }

  .swatch {
    display: grid;
    place-items: center;
    width: 30px;
    height: 30px;
    padding: 0;
    border: 3px solid var(--surface);
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
  }

  .swatch:hover {
    background: var(--accent);
  }

  .swatch[aria-checked="true"] {
    box-shadow: 0 0 0 2px var(--text);
  }

  .note {
    margin: -8px 0 0;
    padding: 8px 12px;
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-small);
    background: var(--accent-soft);
    font-size: 13px;
  }

  .tags {
    display: grid;
    grid-template-columns: minmax(220px, 280px) 1fr;
    gap: 16px;
  }

  .tags.off .checklist {
    opacity: 0.45;
  }

  .checklist {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .checklist label {
    display: flex;
    align-items: center;
    gap: 10px;
    height: 30px;
  }

  .checklist input {
    width: 16px;
    height: 16px;
    margin: 0;
    accent-color: var(--accent);
  }

  .checklist span {
    flex: 1;
  }

  code {
    color: var(--faint);
    font-family: var(--font-mono);
    font-size: 12px;
  }

  .preview {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-width: 0;
  }

  pre {
    flex: 1;
    margin: 0;
    padding: 12px 14px;
    overflow-x: auto;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    font-family: var(--font-mono);
    font-size: 12px;
    line-height: 1.6;
  }

  .faint {
    color: var(--faint);
  }

  .field {
    width: 220px;
    height: 32px;
    padding: 0 10px;
    box-sizing: border-box;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    color: var(--text);
    font: inherit;
  }

  .field.small {
    width: 80px;
    height: 28px;
  }

  .field:focus {
    border-color: var(--accent);
    outline: none;
  }

  .field::placeholder {
    color: var(--faint);
  }

  .select {
    position: relative;
    display: flex;
    align-items: center;
  }

  .select select {
    padding-right: 32px;
    appearance: none;
    cursor: pointer;
  }

  .select :global(svg) {
    position: absolute;
    right: 10px;
    color: var(--muted);
    pointer-events: none;
  }

  .artists {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .chip {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    height: 28px;
    padding: 0 2px 0 10px;
    box-sizing: border-box;
    border: 1px solid var(--border);
    border-radius: 14px;
    background: var(--surface-2);
  }

  .chip code {
    color: var(--text);
    white-space: pre;
  }

  .chip button {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    padding: 0;
    border: none;
    border-radius: 50%;
    background: transparent;
    color: var(--muted);
  }

  .chip button:hover {
    background: var(--border);
    color: var(--text);
  }

  .join {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .shortcuts-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }

  .shortcut-group {
    display: flex;
    flex-direction: column;
  }

  h3 {
    margin: 0 0 4px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .shortcut {
    display: flex;
    align-items: center;
    gap: 8px;
    min-height: 38px;
    border-bottom: 1px solid var(--border);
  }

  .shortcut > span {
    flex: 1;
  }

  .keys {
    display: inline-flex;
    align-items: center;
    justify-content: flex-end;
    gap: 4px;
    min-width: 120px;
    height: 30px;
    padding: 0 8px;
    border-color: transparent;
    background: transparent;
  }

  .keys:hover {
    border-color: var(--border);
  }

  .keys.recording {
    justify-content: center;
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent);
    font-size: 13px;
    font-weight: 600;
  }

  .restore {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border-color: transparent;
    background: transparent;
    color: var(--muted);
  }

  .restore:hover {
    color: var(--text);
  }

  .saved {
    display: flex;
    align-items: center;
    gap: 8px;
    color: var(--muted);
    font-size: 12px;
  }

  .saved :global(svg) {
    color: var(--accent);
  }
</style>
