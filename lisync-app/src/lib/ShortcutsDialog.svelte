<script lang="ts">
  import { X } from "@lucide/svelte";
  import { app, formatStep, settings } from "#lib/app.svelte.js";

  let dialog: HTMLDialogElement | undefined = $state();

  const groups: { label: string; shortcuts: { action: string; keys: string[] }[] }[] = $derived([
    {
      label: "Playback",
      shortcuts: [
        { action: "Play or pause", keys: ["Space"] },
        { action: `Back or forward ${formatStep(settings.sync.seekMs)}`, keys: ["←", "→"] },
      ],
    },
    {
      label: "Syncing, in the Sync tab",
      shortcuts: [
        { action: "Stamp the line", keys: ["Enter"] },
        { action: "Take the last stamp back", keys: ["Backspace"] },
        { action: "Line to stamp up or down", keys: ["↑", "↓"] },
      ],
    },
    {
      label: "Lines, in the Sync tab",
      shortcuts: [
        { action: "Edit the line", keys: ["F2"] },
        { action: "Insert a line below", keys: ["Ctrl", "Enter"] },
        { action: "Split the line while editing", keys: ["Ctrl", "Shift", "S"] },
        { action: "Join with the next line", keys: ["Ctrl", "J"] },
        { action: "Delete the line", keys: ["Delete"] },
      ],
    },
    {
      label: "Lyrics",
      shortcuts: [
        { action: "Undo", keys: ["Ctrl", "Z"] },
        { action: "Redo", keys: ["Ctrl", "Y"] },
        { action: "Save LRC", keys: ["Ctrl", "S"] },
      ],
    },
    {
      label: "View",
      shortcuts: [
        { action: "Larger or smaller text", keys: ["Ctrl", "+", "-"] },
        { action: "Normal text size", keys: ["Ctrl", "0"] },
        { action: "Zoom the waveform", keys: ["Ctrl", "Wheel"] },
        { action: "This list", keys: ["?"] },
      ],
    },
  ]);

  $effect(() => {
    if (app.shortcutsOpen && !dialog?.open) {
      dialog?.showModal();
    } else if (!app.shortcutsOpen && dialog?.open) {
      dialog.close();
    }
  });
</script>

<dialog bind:this={dialog} aria-label="Keyboard shortcuts" onclose={() => (app.shortcutsOpen = false)}>
  <header>
    <h2>Keyboard shortcuts</h2>
    <form method="dialog">
      <button class="icon" aria-label="Close shortcuts" title="Close">
        <X size={18} />
      </button>
    </form>
  </header>
  <div class="groups">
    {#each groups as group (group.label)}
      <section>
        <h3>{group.label}</h3>
        {#each group.shortcuts as shortcut (shortcut.action)}
          <div class="row">
            <span class="action">{shortcut.action}</span>
            <span class="keys">
              {#each shortcut.keys as key (key)}
                <kbd>{key}</kbd>
              {/each}
            </span>
          </div>
        {/each}
      </section>
    {/each}
  </div>
  <p class="hint">In text fields the usual keys work as always: Ctrl+Z, arrows, Enter.</p>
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