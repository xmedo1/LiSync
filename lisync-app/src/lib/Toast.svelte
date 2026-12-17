<script lang="ts">
  import { X } from "@lucide/svelte";
  import { fly } from "svelte/transition";
  import { app } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";

  const text = $derived(app.error || app.message);
  const action = $derived(
    !app.error && app.messageAction?.text === app.message ? app.messageAction : null,
  );

  function dismiss() {
    app.error = "";
    app.message = "";
    app.messageAction = null;
  }

  function runAction() {
    action?.run();
    dismiss();
  }
</script>

{#if text}
  <div
    class="toast"
    class:error={app.error !== ""}
    role="status"
    transition:fly={{ y: 8, duration: 200 }}
  >
    <span>{text}</span>
    {#if action}
      <button class="action" onclick={runAction}>{action.label}</button>
    {/if}
    <button class="icon" aria-label={t("dismiss")} title={t("dismiss")} onclick={dismiss}>
      <X size={16} />
    </button>
    {#key text}
      <div class="time-left" onanimationend={dismiss}></div>
    {/key}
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
    overflow: hidden;
    padding: 10px 10px 10px 14px;
    border: 1px solid var(--border);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius);
    background: var(--surface);
    box-shadow: 0 4px 16px rgb(0 0 0 / 0.25);
  }

  .action {
    flex-shrink: 0;
    border-color: var(--accent);
    color: var(--accent);
    font-weight: 600;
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

  .time-left {
    position: absolute;
    right: 0;
    bottom: 0;
    left: 0;
    height: 3px;
    background: var(--accent);
    transform-origin: left;
    animation: time-left 5s linear forwards;
  }

  .error .time-left {
    background: var(--error);
  }

  .toast:hover .time-left {
    animation-play-state: paused;
  }

  @keyframes time-left {
    from {
      transform: scaleX(1);
    }

    to {
      transform: scaleX(0);
    }
  }
</style>
