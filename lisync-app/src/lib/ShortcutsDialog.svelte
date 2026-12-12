<script lang="ts">
  import { X } from "@lucide/svelte";
  import { app, openSettings } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";
  import { GROUPS, keyLabels, keysOf, labelOf } from "#lib/shortcuts.js";

  let dialog: HTMLDialogElement | undefined = $state();

  const view = $derived([
    { action: t("textSizeKeys"), keys: ["Ctrl", "+", "-"] },
    { action: t("normalTextSize"), keys: ["Ctrl", "0"] },
    { action: t("zoomWaveform"), keys: ["Ctrl", t("wheel")] },
  ]);

  $effect(() => {
    if (app.shortcutsOpen && !dialog?.open) {
      dialog?.showModal();
    } else if (!app.shortcutsOpen && dialog?.open) {
      dialog.close();
    }
  });

  function changeShortcuts() {
    app.shortcutsOpen = false;
    openSettings("shortcuts");
  }
</script>

{#snippet row(action: string, keys: string[])}
  <div class="row">
    <span class="action">{action}</span>
    <span class="keys">
      {#each keys as key (key)}
        <kbd>{key}</kbd>
      {/each}
    </span>
  </div>
{/snippet}

<dialog
  bind:this={dialog}
  aria-label={t("keyboardShortcuts")}
  onclose={() => (app.shortcutsOpen = false)}
>
  <header>
    <h2>{t("keyboardShortcuts")}</h2>
    <div class="actions">
      <button onclick={changeShortcuts}>{t("changeShortcuts")}</button>
      <form method="dialog">
        <button class="icon" aria-label={t("closeShortcuts")} title={t("close")}>
          <X size={18} />
        </button>
      </form>
    </div>
  </header>
  <div class="groups">
    {#each GROUPS as group (group.label)}
      <section>
        <h3>{t(group.label)}</h3>
        {#each group.actions as action (action)}
          {@render row(labelOf(action), keyLabels(keysOf(action)))}
        {/each}
      </section>
    {/each}
    <section>
      <h3>{t("groupView")}</h3>
      {#each view as shortcut (shortcut.action)}
        {@render row(shortcut.action, shortcut.keys)}
      {/each}
    </section>
  </div>
  <p class="hint">{t("textFieldKeys")}</p>
</dialog>

<style>
  dialog {
    width: min(760px, 90vw);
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

  .actions {
    display: flex;
    align-items: center;
    gap: 8px;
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

  .groups {
    padding: 18px 24px 4px;
    column-gap: 32px;
    columns: 2 280px;
  }

  section {
    margin-bottom: 16px;
    break-inside: avoid;
  }

  h3 {
    margin: 0 0 4px;
    color: var(--muted);
    font-size: 12px;
    font-weight: 600;
    letter-spacing: 0.04em;
    text-transform: uppercase;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-height: 32px;
    border-bottom: 1px solid var(--border);
    font-size: 13px;
  }

  .action {
    flex: 1;
  }

  .keys {
    display: inline-flex;
    gap: 4px;
  }

  .hint {
    margin: 0;
    padding: 0 24px 18px;
    color: var(--muted);
    font-size: 12px;
  }
</style>
