<script lang="ts">
  import { app, type Tab } from "#lib/app.svelte.js";

  const tabs: { id: Tab; label: string }[] = [
    { id: "text", label: "Text" },
    { id: "sync", label: "Sync" },
    { id: "preview", label: "Preview" },
  ];
</script>

<div class="tabs" role="tablist">
  {#each tabs as tab (tab.id)}
    <button
      role="tab"
      aria-selected={app.tab === tab.id}
      class:active={app.tab === tab.id}
      onclick={() => (app.tab = tab.id)}
    >
      {tab.label}
    </button>
  {/each}
</div>

<style>
  .tabs {
    display: flex;
    gap: 0.25rem;
    padding: 0 1rem;
    border-bottom: 1px solid var(--border);
    background: var(--surface);
  }

  button {
    margin-bottom: -1px;
    padding: 0.5rem 0.9rem;
    border: none;
    border-bottom: 2px solid transparent;
    border-radius: 0;
    background: none;
    color: var(--muted);
  }

  button:hover {
    color: var(--text);
  }

  .active {
    border-bottom-color: var(--accent);
    color: var(--text);
    font-weight: 600;
  }
</style>