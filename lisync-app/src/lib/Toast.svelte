<script lang="ts">
  import { X } from "@lucide/svelte";
  import { app } from "#lib/app.svelte.js";

  function dismiss() {
    app.error = "";
    app.saved = "";
  }
</script>

{#if app.error || app.saved}
  <div class="toast" class:error={app.error !== ""} role="status">
    <span>{app.error || app.saved}</span>
    <button class="icon" aria-label="Dismiss" title="Dismiss" onclick={dismiss}>
      <X size={16} />
    </button>
  </div>
{/if}

<style>
  .toast {
    position: absolute;
    right: 20px;
    bottom: calc(100% + 12px);
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 12px;
    max-width: 480px;
    padding: 10px 10px 10px 14px;
    border: 1px solid var(--border);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius);
    background: var(--surface);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.25);
  }

  .toast.error {
    border-left-color: var(--error);
  }

  .icon {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border-color: transparent;
    background: transparent;
    color: var(--muted);
  }
</style>