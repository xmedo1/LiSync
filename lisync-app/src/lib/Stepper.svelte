<script lang="ts">
  import { Minus, Plus } from "@lucide/svelte";
  import { formatNumber, t } from "#lib/i18n/index.svelte.js";

  let {
    label,
    value,
    min,
    max,
    step,
    unit,
    onchange,
  }: {
    label: string;
    value: number;
    min: number;
    max: number;
    step: number;
    unit: "ms" | "s";
    onchange: (value: number) => void;
  } = $props();

  const scale = $derived(unit === "s" ? 1000 : 1);
  const shown = $derived(formatNumber(value / scale, { useGrouping: false }));

  function clamp(ms: number) {
    return Math.min(Math.max(ms, min), max);
  }

  function change(direction: number) {
    onchange(clamp(Math.round((value + direction * step) / step) * step));
  }

  function commit(input: HTMLInputElement) {
    const text = input.value.trim().replace(",", ".");
    const typed = Number(text);
    if (text !== "" && Number.isFinite(typed)) {
      const ms = clamp(Math.round((typed * scale) / 10) * 10);
      if (ms !== value) {
        onchange(ms);
        return;
      }
    }
    input.value = shown;
  }

  function onKeyDown(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (event.key === "Enter") {
      event.currentTarget.blur();
    } else if (event.key === "Escape") {
      event.preventDefault();
      event.currentTarget.value = shown;
      event.currentTarget.blur();
    } else if (event.key === "ArrowUp" || event.key === "ArrowDown") {
      event.preventDefault();
      change(event.key === "ArrowUp" ? 1 : -1);
    }
  }
</script>

<div class="stepper" role="group" aria-label={label}>
  <button aria-label={t("less")} disabled={value <= min} onclick={() => change(-1)}>
    <Minus size={16} />
  </button>
  <label>
    <input
      inputmode="decimal"
      spellcheck="false"
      aria-label={`${label} (${unit})`}
      value={shown}
      onblur={(event) => commit(event.currentTarget)}
      onkeydown={onKeyDown}
    />
    <span>{unit}</span>
  </label>
  <button aria-label={t("more")} disabled={value >= max} onclick={() => change(1)}>
    <Plus size={16} />
  </button>
</div>

<style>
  .stepper {
    display: inline-flex;
    align-items: center;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
  }

  button {
    display: grid;
    place-items: center;
    width: 34px;
    height: 34px;
    padding: 0;
    border: none;
    background: transparent;
    color: var(--muted);
  }

  button:hover:not(:disabled) {
    color: var(--text);
  }

  button:disabled {
    opacity: 0.35;
  }

  label {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 3px;
    min-width: 76px;
    cursor: text;
  }

  input {
    width: 4ch;
    padding: 2px 0;
    border: none;
    border-bottom: 1px dashed var(--border);
    background: transparent;
    color: var(--text);
    font: inherit;
    font-weight: 600;
    font-variant-numeric: tabular-nums;
    text-align: right;
  }

  input:focus {
    border-bottom: 1px solid var(--accent);
    outline: none;
  }

  span {
    color: var(--muted);
    font-size: 13px;
  }
</style>
