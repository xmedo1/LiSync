<script lang="ts">
  import { Copy, Minus, Square, X } from "@lucide/svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { t } from "#lib/i18n/index.svelte.js";

  const appWindow = getCurrentWindow();
  let maximized = $state(false);

  $effect(() => {
    const update = () => {
      void appWindow.isMaximized().then((value) => (maximized = value));
    };
    update();
    const unlisten = appWindow.onResized(update);
    return () => {
      void unlisten.then((stop) => stop());
    };
  });
</script>

<div class="window-controls">
  <button aria-label={t("minimize")} title={t("minimize")} onclick={() => appWindow.minimize()}>
    <Minus />
  </button>
  <button
    aria-label={maximized ? t("restore") : t("maximize")}
    title={maximized ? t("restore") : t("maximize")}
    onclick={() => appWindow.toggleMaximize()}
  >
    {#if maximized}
      <Copy />
    {:else}
      <Square />
    {/if}
  </button>
  <button
    class="close"
    aria-label={t("close")}
    title={t("close")}
    onclick={() => appWindow.close()}
  >
    <X />
  </button>
</div>

<style>
  .window-controls {
    display: flex;
    gap: 0.15rem;
    margin-left: 0.25rem;
    padding-left: 0.6rem;
    border-left: 1px solid var(--border);
  }

  button {
    display: grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: none;
    border-radius: 0.5rem;
    background: none;
    color: var(--muted);
  }

  button:hover {
    background: var(--background);
    color: var(--text);
  }

  .close:hover {
    background: #dc2626;
    color: #ffffff;
  }

  button :global(svg) {
    width: 1rem;
    height: 1rem;
  }
</style>
