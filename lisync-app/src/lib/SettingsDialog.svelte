<script lang="ts">
  import { Check, X } from "@lucide/svelte";
  import Segmented from "#lib/Segmented.svelte";
  import Toggle from "#lib/Toggle.svelte";
  import {
    app,
    resetSettings,
    saveSettings,
    setTextSize,
    settings,
    type Accent,
    type SettingsSection,
    type TextSize,
    type Theme,
    type TitleBar,
    type WaveformLook,
  } from "#lib/app.svelte.js";

  let dialog: HTMLDialogElement | undefined = $state();
  let confirmingReset = $state(false);

  const sections: { id: SettingsSection; label: string }[] = [
    { id: "general", label: "General" },
    { id: "appearance", label: "Appearance" },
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

  const titleBarWaits = $derived((settings.titleBar === "system") !== app.systemFrame);

  $effect(() => {
    if (app.settingsOpen && !dialog?.open) {
      dialog?.showModal();
    } else if (!app.settingsOpen && dialog?.open) {
      dialog.close();
    }
  });

  function closed() {
    app.settingsOpen = false;
    confirmingReset = false;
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

{#snippet heading(name: string, hint: string)}
  <div class="heading">
    <span class="name">{name}</span>
    <span class="hint">{hint}</span>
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

          <div class="row inline danger-zone">
            {@render heading(
              "Reset all settings",
              "Back to how LiSync came. Your songs and lyrics are not touched.",
            )}
            <button class="danger" onclick={reset} onblur={() => (confirmingReset = false)}>
              {confirmingReset ? "Click again to reset" : "Reset..."}
            </button>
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