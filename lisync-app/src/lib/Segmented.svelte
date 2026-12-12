<script lang="ts" generics="T extends string">
  type Option = { value: T; label: string };

  let {
    label,
    options,
    value,
    onchange,
  }: { label: string; options: Option[]; value: T; onchange: (value: T) => void } = $props();
</script>

<div class="segmented" role="radiogroup" aria-label={label}>
  {#each options as option (option.value)}
    <button
      role="radio"
      aria-checked={option.value === value}
      class:selected={option.value === value}
      onclick={() => onchange(option.value)}
    >
      {option.label}
    </button>
  {/each}
</div>

<style>
  .segmented {
    display: inline-flex;
    gap: 2px;
    padding: 3px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--background);
  }

  button {
    height: 30px;
    padding: 0 14px;
    border: none;
    background: transparent;
    color: var(--muted);
  }

  button:hover:not(.selected) {
    color: var(--text);
  }

  button.selected {
    background: var(--surface);
    color: var(--text);
    font-weight: 600;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.2);
  }
</style>
