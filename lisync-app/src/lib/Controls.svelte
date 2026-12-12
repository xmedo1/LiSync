<script lang="ts">
  import { Play } from "@lucide/svelte";
  import {
    app,
    deleteLine,
    formatStep,
    insertLine,
    joinWithNext,
    nudge,
    nudgeTarget,
    playLine,
    settings,
    shiftFrom,
    splitEditedLine,
    startEditing,
  } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";
  import { withKeys } from "#lib/shortcuts.js";

  const target = $derived(nudgeTarget());
  const selected = $derived(app.lyrics.next < app.lyrics.lines.length ? app.lyrics.next : null);

  function keepFocus(event: MouseEvent) {
    event.preventDefault();
  }
  const step = $derived(formatStep(settings.sync.nudgeMs));
</script>

<div class="toolbar" role="toolbar" aria-label={t("line")}>
  <span class="label">{t("lineNumber", { number: selected === null ? "–" : selected + 1 })}</span>
  <button
    onclick={() => startEditing()}
    disabled={selected === null || app.editing !== null}
    title={t("editHint", { action: withKeys(t("editText"), "editLine") })}
  >
    {t("edit")}
  </button>
  <button onclick={insertLine} title={withKeys(t("insertHint"), "insertLine")}>
    {t("insert")}
  </button>
  <button
    onmousedown={keepFocus}
    onclick={splitEditedLine}
    disabled={app.editing === null}
    title={withKeys(t("splitHint"), "splitLine")}
  >
    {t("split")}
  </button>
  <button
    onclick={joinWithNext}
    disabled={selected === null || selected + 1 >= app.lyrics.lines.length}
    title={withKeys(t("joinHint"), "joinLines")}
  >
    {t("join")}
  </button>
  <button
    onclick={deleteLine}
    disabled={selected === null}
    title={withKeys(t("deleteHint"), "deleteLine")}
  >
    {t("delete")}
  </button>
  <button
    class="play"
    onclick={playLine}
    disabled={target === null}
    title={withKeys(t("playLineHint"), "playLine")}
  >
    <Play size={14} />
    {t("play")}
  </button>
  <div class="group">
    <span class="label">{t("time")}</span>
    <button
      onclick={() => nudge(false)}
      disabled={target === null}
      title={withKeys(t("nudgeEarlierHint", { step }), "nudgeEarlier")}
    >
      −{step}
    </button>
    <button
      onclick={() => nudge(true)}
      disabled={target === null}
      title={withKeys(t("nudgeLaterHint", { step }), "nudgeLater")}
    >
      +{step}
    </button>
    <span class="label later">{t("andLater")}</span>
    <button
      onclick={() => shiftFrom(false)}
      disabled={target === null}
      title={withKeys(t("shiftEarlierHint", { step }), "shiftEarlier")}
    >
      −{step}
    </button>
    <button
      onclick={() => shiftFrom(true)}
      disabled={target === null}
      title={withKeys(t("shiftLaterHint", { step }), "shiftLater")}
    >
      +{step}
    </button>
  </div>
</div>

<style>
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }

  .toolbar button {
    height: 28px;
    padding: 0 10px;
    font-size: 13px;
  }

  .label {
    margin-right: 4px;
    color: var(--muted);
    font-size: 12px;
  }

  .play {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .group {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-left: auto;
  }

  .label.later {
    margin-left: 8px;
  }
</style>
