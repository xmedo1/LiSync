<script lang="ts">
  import Keys from "#lib/Keys.svelte";
  import { app } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";

  const total = $derived(app.lyrics.lines.length);
  const synced = $derived(app.lyrics.lines.filter((line) => line.time !== null).length);
</script>

<div class="status">
  <span class="count">{t("syncedOfTotal", { synced, total })}</span>
  <progress max={Math.max(total, 1)} value={synced}></progress>
  <span class="keys">
    <span><Keys action="stamp" /> {t("hintStamp")}</span>
    <span><Keys action="unstamp" /> {t("hintUnstamp")}</span>
    <span><Keys action="previousLine" /> <Keys action="nextLine" /> {t("hintSkip")}</span>
    <span><Keys action="playPause" /> {t("hintPlayPause")}</span>
  </span>
</div>

<style>
  .status {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 10px;
    color: var(--muted);
    font-size: 13px;
  }

  .count {
    color: var(--text);
    font-weight: 600;
    font-variant-numeric: tabular-nums;
  }

  progress {
    width: 120px;
    height: 6px;
    border: none;
    border-radius: 3px;
    background: var(--surface-2);
    appearance: none;
  }

  progress::-webkit-progress-bar {
    border-radius: 3px;
    background: var(--surface-2);
  }

  progress::-webkit-progress-value {
    border-radius: 3px;
    background: var(--accent);
  }

  .keys {
    display: flex;
    flex-wrap: wrap;
    gap: 6px 16px;
    margin-left: auto;
  }
</style>
