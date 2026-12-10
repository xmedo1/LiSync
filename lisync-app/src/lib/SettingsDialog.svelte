<script lang="ts">
  import { Check, X } from "@lucide/svelte";
  import Segmented from "#lib/Segmented.svelte";
  import {
    app,
    saveSettings,
    setTextSize,
    settings,
    type Accent,
    type TextSize,
    type Theme,
    type TitleBar,
    type WaveformLook,
  } from "#lib/app.svelte.js";

  let dialog: HTMLDialogElement | undefined = $state();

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

  export function open() {
    dialog?.showModal();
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

<dialog bind:this={dialog} aria-label="Settings">
  <header>
    <h2>Settings</h2>
    <form method="dialog">
      <button class="icon" aria-label="Close settings" title="Close">
        <X size={18} />
      </button>
    </form>
  </header>

  <div class="rows">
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
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, 90vw);
    padding: 0;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 16px 14px 24px;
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

  .rows {
    display: flex;
    flex-direction: column;
    gap: 20px;
    padding: 24px;
  }

  .row {
    display: grid;
    grid-template-columns: minmax(160px, 220px) max-content;
    align-items: center;
    gap: 16px;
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
</style>