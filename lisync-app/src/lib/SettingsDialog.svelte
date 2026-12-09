<script lang="ts">
  import { Check } from "@lucide/svelte";
  import {
    saveSettings,
    settings,
    type Accent,
    type Theme,
    type TitleBar,
  } from "#lib/app.svelte.js";

  let dialog: HTMLDialogElement | undefined = $state();

  const themes: { id: Theme; label: string }[] = [
    { id: "system", label: "System" },
    { id: "light", label: "Light" },
    { id: "dark", label: "Dark" },
  ];

  const accents: { id: Accent; label: string }[] = [
    { id: "green", label: "Green" },
    { id: "blue", label: "Blue" },
    { id: "violet", label: "Violet" },
    { id: "orange", label: "Orange" },
    { id: "rose", label: "Rose" },
  ];

  const titleBars: { id: TitleBar; label: string }[] = [
    { id: "custom", label: "LiSync" },
    { id: "system", label: "System" },
  ];

  export function open() {
    dialog?.showModal();
  }

  function setTheme(theme: Theme) {
    settings.theme = theme;
    saveSettings();
  }

  function setTitleBar(titleBar: TitleBar) {
    settings.titleBar = titleBar;
    saveSettings();
  }

  function setAccent(accent: Accent) {
    settings.accent = accent;
    saveSettings();
  }
</script>

<dialog bind:this={dialog}>
  <h2>Settings</h2>
  <fieldset>
    <legend>Theme</legend>
    {#each themes as theme (theme.id)}
      <label>
        <input
          type="radio"
          name="theme"
          checked={settings.theme === theme.id}
          onchange={() => setTheme(theme.id)}
        />
        {theme.label}
      </label>
    {/each}
  </fieldset>
  <fieldset>
    <legend>Accent colour</legend>
    <div class="swatches" role="radiogroup" aria-label="Accent colour">
      {#each accents as accent (accent.id)}
        <button
          class="swatch"
          data-accent={accent.id}
          role="radio"
          aria-checked={settings.accent === accent.id}
          aria-label={accent.label}
          title={accent.label}
          onclick={() => setAccent(accent.id)}
        >
          {#if settings.accent === accent.id}
            <Check />
          {/if}
        </button>
      {/each}
    </div>
  </fieldset>
  <fieldset>
    <legend>Title bar</legend>
    <p class="note">Changes the next time LiSync starts.</p>
    {#each titleBars as titleBar (titleBar.id)}
      <label>
        <input
          type="radio"
          name="title-bar"
          checked={settings.titleBar === titleBar.id}
          onchange={() => setTitleBar(titleBar.id)}
        />
        {titleBar.label}
      </label>
    {/each}
  </fieldset>
  <form method="dialog">
    <button class="primary">Close</button>
  </form>
</dialog>

<style>
  dialog {
    width: min(26rem, 90vw);
    padding: 1.25rem;
    border: 1px solid var(--border);
    border-radius: 0.75rem;
    background: var(--surface);
    color: var(--text);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.4);
  }

  h2 {
    margin: 0 0 1rem;
    font-size: 1.2rem;
  }

  fieldset {
    display: flex;
    flex-direction: column;
    gap: 0.4rem;
    margin: 0 0 1rem;
    padding: 0;
    border: none;
  }

  legend {
    margin-bottom: 0.4rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  label {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  input {
    accent-color: var(--accent);
  }

  .swatches {
    display: flex;
    gap: 0.6rem;
  }

  .swatch {
    display: grid;
    place-items: center;
    width: 1.9rem;
    height: 1.9rem;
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

  .swatch :global(svg) {
    width: 1rem;
    height: 1rem;
  }

  .note {
    margin: 0 0 0.2rem;
    color: var(--muted);
    font-size: 0.85rem;
  }

  form {
    display: flex;
    justify-content: flex-end;
    margin-top: 0.25rem;
  }
</style>