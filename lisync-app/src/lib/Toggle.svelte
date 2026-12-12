<script lang="ts">
  let {
    label,
    checked,
    onchange,
  }: { label: string; checked: boolean; onchange: (checked: boolean) => void } = $props();
</script>

<button
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class:on={checked}
  onclick={() => onchange(!checked)}
>
  <span></span>
</button>

<style>
  button {
    flex: none;
    display: flex;
    width: 40px;
    height: 22px;
    padding: 2px;
    border: none;
    border-radius: 11px;
    background: var(--border);
    transition: background 0.15s;
  }

  button.on {
    justify-content: flex-end;
    background: var(--accent);
  }

  span {
    width: 18px;
    height: 18px;
    border-radius: 50%;
    background: #ffffff;
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.3);
  }
</style>
