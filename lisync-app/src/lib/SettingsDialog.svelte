<script lang="ts">
  import { saveSettings, settings, type Theme } from "#lib/app.svelte.js";

  let dialog: HTMLDialogElement | undefined = $state();

  const themes: { id: Theme; label: string }[] = [
    { id: "system", label: "System" },
    { id: "light", label: "Light" },
    { id: "dark", label: "Dark" },
  ];

  export function open() {
    dialog?.showModal();
  }

  function setTheme(theme: Theme) {
    settings.theme = theme;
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
    margin: 0;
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

  form {
    display: flex;
    justify-content: flex-end;
    margin-top: 1.25rem;
  }
</style>