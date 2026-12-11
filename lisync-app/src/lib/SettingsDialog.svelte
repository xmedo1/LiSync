<script lang="ts">
  import { Check, RotateCcw, X } from "@lucide/svelte";
  import Segmented from "#lib/Segmented.svelte";
  import Stepper from "#lib/Stepper.svelte";
  import Toggle from "#lib/Toggle.svelte";
  import {
    app,
    previewLrcHeader,
    resetSettings,
    saveSettings,
    setBreaks,
    setTextSize,
    settings,
    type Accent,
    type HeaderTags,
    type SaveLocation,
    type SettingsSection,
    type TextSize,
    type Theme,
    type TitleBar,
    type WaveformLook,
  } from "#lib/app.svelte.js";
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

  const sections: { id: SettingsSection; label: string }[] = [
    { id: "general", label: "General" },
    { id: "appearance", label: "Appearance" },
    { id: "lrc", label: "LRC file" },
    { id: "sync", label: "Syncing" },
    { id: "shortcuts", label: "Shortcuts" },
  ];

  const themes: { value: Theme; label: string }[] = [
    { value: "system", label: "System" },
    { value: "light", label: "Light" },
    { value: "dark", label: "Dark" },
  ];

  const accents: { value: Accent; label: string }[] = [
    { value: "green", label: "Green" },
    { value: "blue", label: "Blue" },
    { value: "violet", label: "Violet" },
    { value: "orange", label: "Orange" },
    { value: "rose", label: "Rose" },
  ];

  const textSizes: { value: TextSize; label: string }[] = [
    { value: "small", label: "Small" },
    { value: "normal", label: "Normal" },
    { value: "large", label: "Large" },
  ];

  const waveforms: { value: WaveformLook; label: string }[] = [
    { value: "bars", label: "Bars" },
    { value: "peaks", label: "Peaks" },
    { value: "smooth", label: "Smooth" },
  ];

  const titleBars: { value: TitleBar; label: string }[] = [
    { value: "custom", label: "LiSync" },
    { value: "system", label: "System" },
  ];

  const tags: { key: keyof HeaderTags; label: string; code: string }[] = [
    { key: "title", label: "Title", code: "[ti]" },
    { key: "artist", label: "Artist", code: "[ar]" },
    { key: "album", label: "Album", code: "[al]" },
    { key: "lyricist", label: "Lyrics by", code: "[au]" },
    { key: "syncedBy", label: "Synced by", code: "[by]" },
    { key: "length", label: "Length", code: "[length]" },
    { key: "program", label: "Made with LiSync", code: "[re] [ve]" },
  ];

  const saveLocations: { value: SaveLocation; label: string }[] = [
    { value: "nextToSong", label: "Next to the song" },
    { value: "askEveryTime", label: "Ask every time" },
  ];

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
      title: "Song title",
      artist: ["Main artist", "Guest artist"].join(settings.artists.joinWith),
      album: "Album",
      lyricist: "Songwriter",
      syncedBy: settings.syncedBy || "Your name",
    };
    void app.song;
    void $state.snapshot(app.lyrics.details);
    const request = ++previewRequest;
    previewLrcHeader(tags, sample).then((text) => {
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
      shortcutNote = `${keyLabels(keys).join("+")} is kept for LiSync itself. Try other keys.`;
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
        : `${keyLabels(keys).join("+")} was taken from "${labelOf(takenFrom)}", which now has no shortcut.`;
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

  function setRememberVolume(remember: boolean) {
    settings.rememberVolume = remember;
    saveSettings();
  }

  function setReopenLastSong(reopen: boolean) {
    settings.reopenLastSong = reopen;
    saveSettings();
  }

  function setTag(key: keyof HeaderTags, on: boolean) {
    settings.headerTags[key] = on;
    saveSettings();
  }

  function setSyncedBy(name: string) {
    settings.syncedBy = name;
    saveSettings();
  }

  function addSeparator() {
    if (newSeparator !== "" && !settings.artists.separators.includes(newSeparator)) {
      settings.artists.separators.push(newSeparator);
      saveSettings();
    }
    newSeparator = "";
  }

  function removeSeparator(separator: string) {
    settings.artists.separators = settings.artists.separators.filter((item) => item !== separator);
    saveSettings();
  }

  function setJoinWith(text: string) {
    settings.artists.joinWith = text;
    saveSettings();
  }

  function setSaveLocation(location: SaveLocation) {
    settings.saveLocation = location;
    saveSettings();
  }

  function setAskBeforeReplacing(ask: boolean) {
    settings.askBeforeReplacing = ask;
    saveSettings();
  }

  function setReaction(ms: number) {
    settings.sync.reactionMs = ms;
    saveSettings();
  }

  function setSeekStep(ms: number) {
    settings.sync.seekMs = ms;
    saveSettings();
  }

  function setNudgeStep(ms: number) {
    settings.sync.nudgeMs = ms;
    saveSettings();
  }

  function setTheme(theme: Theme) {
    settings.theme = theme;
    saveSettings();
  }

  function setAccent(accent: Accent) {
    settings.accent = accent;
    saveSettings();
  }

  function setWaveform(look: WaveformLook) {
    settings.waveform = look;
    saveSettings();
  }

  function setTitleBar(titleBar: TitleBar) {
    settings.titleBar = titleBar;
    saveSettings();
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

<dialog bind:this={dialog} aria-label="Settings" onclose={closed} onclick={clickedBackdrop}>
  <div class="box">
    <header>
      <h2>Settings</h2>
      <form method="dialog">
        <button class="icon" aria-label="Close settings" title="Close">
          <X size={18} />
        </button>
      </form>
    </header>

    <div class="body">
      <nav aria-label="Settings sections">
        {#each sections as section (section.id)}
          <button
            class:active={app.settingsSection === section.id}
            aria-current={app.settingsSection === section.id ? "page" : undefined}
            onclick={() => (app.settingsSection = section.id)}
          >
            <span class="dot"></span>
            {section.label}
          </button>
        {/each}
      </nav>

      <div class="content">
        {#if app.settingsSection === "general"}
          <div class="row inline">
            {@render heading("Remember the volume", "Start at the volume you used last time")}
            <Toggle
              label="Remember the volume"
              checked={settings.rememberVolume}
              onchange={setRememberVolume}
            />
          </div>

          <div class="row inline">
            {@render heading(
              "Reopen the last song",
              "Start with the song and lyrics you had open when you closed LiSync",
            )}
            <Toggle
              label="Reopen the last song"
              checked={settings.reopenLastSong}
              onchange={setReopenLastSong}
            />
          </div>

          <div class="row inline danger-zone">
            {@render heading(
              "Reset all settings",
              "Back to how LiSync came. Your songs and lyrics are not touched.",
            )}
            <button class="danger" onclick={reset} onblur={() => (confirmingReset = false)}>
              {confirmingReset ? "Click again to reset" : "Reset..."}
            </button>
          </div>
        {:else if app.settingsSection === "appearance"}
          <div class="row">
            {@render heading("Theme", "Follow the system or pick one")}
            <Segmented label="Theme" options={themes} value={settings.theme} onchange={setTheme} />
          </div>

          <div class="row">
            {@render heading("Accent color", "Buttons, markers, the current line")}
            <div class="swatches" role="radiogroup" aria-label="Accent color">
              {#each accents as accent (accent.value)}
                <button
                  class="swatch"
                  data-accent={accent.value}
                  role="radio"
                  aria-checked={settings.accent === accent.value}
                  aria-label={accent.label}
                  title={accent.label}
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
            {@render heading("Text size", "Also Ctrl + and Ctrl -, Ctrl 0 for normal")}
            <Segmented
              label="Text size"
              options={textSizes}
              value={settings.textSize}
              onchange={setTextSize}
            />
          </div>

          <div class="row">
            {@render heading("Waveform", "How the song is drawn under the lyrics")}
            <Segmented
              label="Waveform"
              options={waveforms}
              value={settings.waveform}
              onchange={setWaveform}
            />
          </div>

          <div class="row">
            {@render heading("Title bar", "System: your desktop's own frame, shadow and buttons")}
            <Segmented
              label="Title bar"
              options={titleBars}
              value={settings.titleBar}
              onchange={setTitleBar}
            />
          </div>
          {#if titleBarWaits}
            <p class="note" role="status">The title bar changes the next time LiSync starts.</p>
          {/if}
        {:else if app.settingsSection === "lrc"}
          <div class="row inline">
            {@render heading(
              "Song tags at the top",
              "Title, artist and the rest, so players can show them",
            )}
            <Toggle
              label="Song tags at the top"
              checked={settings.headerTags.enabled}
              onchange={(on) => setTag("enabled", on)}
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
                  <span>{tag.label}</span>
                  <code>{tag.code}</code>
                </label>
              {/each}
            </div>
            <div class="preview">
              <span class="hint">{app.song ? "Preview with this song" : "Preview"}</span>
              <pre>{#if preview}{preview}{:else}<span class="faint"
                    >Nothing - the file starts with the lyrics</span
                  >
{/if}<span class="faint">[00:12.40]First line of the lyrics</span></pre>
            </div>
          </div>

          <div class="row">
            {@render heading("Synced by", "Filled in for every song you open")}
            <input
              class="field"
              spellcheck="false"
              placeholder="Your name"
              value={settings.syncedBy}
              oninput={(event) => setSyncedBy(event.currentTarget.value)}
            />
          </div>

          <div class="row">
            {@render heading(
              "Several artists",
              "Names in the audio file are split at these and joined again",
            )}
            <div class="artists">
              <div class="chips">
                {#each settings.artists.separators as separator (separator)}
                  <span class="chip">
                    <code>{separator}</code>
                    <button
                      aria-label={`Remove ${separator}`}
                      title="Remove"
                      onclick={() => removeSeparator(separator)}
                    >
                      <X size={14} />
                    </button>
                  </span>
                {/each}
                <input
                  class="field small"
                  spellcheck="false"
                  placeholder="Add..."
                  aria-label="Add a separator"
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
                <span class="hint">Join with</span>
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
            {@render heading("Where to save")}
            <Segmented
              label="Where to save"
              options={saveLocations}
              value={settings.saveLocation}
              onchange={setSaveLocation}
            />
          </div>

          <div class="row inline">
            {@render heading(
              "Ask before replacing",
              "When an .lrc file with that name is already next to the song",
            )}
            <Toggle
              label="Ask before replacing"
              checked={settings.askBeforeReplacing}
              onchange={setAskBeforeReplacing}
            />
          </div>
        {:else if app.settingsSection === "sync"}
          <div class="row">
            {@render heading(
              "Reaction time",
              "Each time is set this much earlier, to make up for how fast you press",
            )}
            <Stepper
              label="Reaction time"
              value={settings.sync.reactionMs}
              min={0}
              max={500}
              step={10}
              unit="ms"
              onchange={setReaction}
            />
          </div>

          <div class="row">
            {@render heading("Seek step", "The ← → keys and the buttons next to Play")}
            <Stepper
              label="Seek step"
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
              "Fine-tune step",
              `${keysText("nudgeEarlier")}, ${keysText("nudgeLater")} and the time buttons in the Sync tab`,
            )}
            <Stepper
              label="Fine-tune step"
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
              "Empty lines are breaks",
              settings.sync.emptyLinesAreBreaks
                ? "An empty line between verses gets a time of its own, for an instrumental part"
                : "Empty lines only separate verses in the text and are skipped when syncing",
            )}
            <Toggle
              label="Empty lines are breaks"
              checked={settings.sync.emptyLinesAreBreaks}
              onchange={setBreaks}
            />
          </div>
        {:else if app.settingsSection === "shortcuts"}
          <div class="shortcuts-top">
            <span class="hint">Click a shortcut, then press the new keys. Esc cancels.</span>
            <button disabled={!shortcutsChanged} onclick={resetAllShortcuts}>Reset all</button>
          </div>
          {#if shortcutNote}
            <p class="note" role="status">{shortcutNote}</p>
          {/if}

          {#each GROUPS as group (group.label)}
            <section class="shortcut-group">
              <h3>{group.label}</h3>
              {#each group.actions as action (action)}
                <div class="shortcut">
                  <span>{labelOf(action)}</span>
                  {#if keysOf(action) !== defaultKeysOf(action)}
                    <button
                      class="restore"
                      aria-label={`Back to ${keyLabels(defaultKeysOf(action)).join("+")}`}
                      title={`Back to ${keyLabels(defaultKeysOf(action)).join("+")}`}
                      onclick={() => giveKeys(action, defaultKeysOf(action))}
                    >
                      <RotateCcw size={14} />
                    </button>
                  {/if}
                  <button
                    class="keys"
                    class:recording={recording === action}
                    aria-label={`Shortcut for ${labelOf(action)}`}
                    onclick={() => startRecording(action)}
                    onkeydown={record}
                    onblur={() => {
                      if (recording === action) {
                        recording = null;
                      }
                    }}
                  >
                    {#if recording === action}
                      Press keys...
                    {:else if keysOf(action) === ""}
                      <span class="faint">None</span>
                    {:else}
                      {#each keyLabels(keysOf(action)) as key, index (index)}<kbd>{key}</kbd>{/each}
                    {/if}
                  </button>
                </div>
              {/each}
            </section>
          {/each}
          <p class="hint">In text fields the usual keys work as always: Ctrl+Z, arrows, Enter.</p>
        {/if}
      </div>
    </div>

    <footer>
      <span class="saved">
        <Check size={14} />
        Changes are saved right away
      </span>
      <form method="dialog">
        <button class="primary">Done</button>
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