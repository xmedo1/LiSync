<script lang="ts">
  import { Folder, Music, X } from "@lucide/svelte";
  import {
    app,
    closeSong,
    openFolder,
    openSettings,
    openSong,
    setDetails,
    settings,
    type Details,
    type FileInfo,
  } from "#lib/app.svelte.js";
  import { formatNumber, t, type Key } from "#lib/i18n/index.svelte.js";

  type Field = { key: keyof Details; label: Key; tag: string; placeholder?: Key; wide?: boolean };

  const fields: Field[] = [
    { key: "title", label: "title", tag: "[ti]" },
    {
      key: "artist",
      label: "artist",
      tag: "[ar]",
      placeholder: "artistPlaceholder",
      wide: true,
    },
    { key: "album", label: "album", tag: "[al]" },
    { key: "lyricist", label: "lyricist", tag: "[au]", placeholder: "lyricistPlaceholder" },
    { key: "syncedBy", label: "syncedBy", tag: "[by]", placeholder: "yourName" },
  ];

  const shownFields = $derived(
    settings.headerTags.enabled ? fields.filter((field) => settings.headerTags[field.key]) : [],
  );

  function kilohertz(hz: number) {
    return `${formatNumber(hz / 1000, { maximumFractionDigits: 1 })} kHz`;
  }

  function quality(file: FileInfo) {
    const parts = [file.format];
    if (file.bitDepth !== null && file.sampleRateHz !== null) {
      parts.push(`${file.bitDepth}-bit / ${kilohertz(file.sampleRateHz)}`);
    } else {
      if (file.bitrateKbps !== null) {
        parts.push(`${file.bitrateKbps} kbps`);
      }
      if (file.sampleRateHz !== null) {
        parts.push(kilohertz(file.sampleRateHz));
      }
    }
    return parts.filter((part) => part !== "").join(" · ");
  }

  function moreDetails(file: FileInfo, length: string | null) {
    const parts: string[] = [];
    if (file.channels === 1) {
      parts.push(t("mono"));
    } else if (file.channels === 2) {
      parts.push(t("stereo"));
    } else if (file.channels !== null) {
      parts.push(t("channels", { count: file.channels }));
    }
    if (file.size !== null) {
      const megabytes = formatNumber(file.size / 1_000_000, {
        minimumFractionDigits: 1,
        maximumFractionDigits: 1,
      });
      parts.push(`${megabytes} MB`);
    }
    if (length !== null) {
      parts.push(length.split(".")[0]);
    }
    return parts.join(" · ");
  }

  function onFieldInput(event: Event & { currentTarget: HTMLInputElement }, key: keyof Details) {
    void setDetails({ ...app.lyrics.details, [key]: event.currentTarget.value });
  }
</script>

{#if app.song}
  <section class="card">
    <div class="file">
      <div class="about">
        {#if app.cover}
          <img src={app.cover} alt={t("albumArt")} />
        {:else}
          <div class="no-cover"><Music /></div>
        {/if}
        <div class="names">
          <span class="name" title={app.song}>{app.song}</span>
          {#if app.file}
            <span class="detail">{quality(app.file)}</span>
            <span class="detail">{moreDetails(app.file, app.length)}</span>
          {/if}
        </div>
      </div>
      <div class="actions">
        <button class="change" onclick={() => openSong()}>{t("changeFile")}</button>
        <button
          class="close"
          aria-label={t("closeAudio")}
          title={t("closeAudioHint")}
          onclick={closeSong}
        >
          <X size={16} />
        </button>
      </div>
    </div>
    <div class="fields">
      {#each shownFields as field (field.key)}
        <label class:wide={field.wide}>
          <span class="label">
            {t(field.label)}
            <code>{field.tag}</code>
          </span>
          <input
            spellcheck="false"
            value={app.lyrics.details[field.key]}
            placeholder={field.placeholder && t(field.placeholder)}
            oninput={(event) => onFieldInput(event, field.key)}
          />
        </label>
      {:else}
        <p class="tags-off">
          {settings.headerTags.enabled ? t("allTagsOff") : t("tagsOff")}
          <button class="link" onclick={() => openSettings("lrc")}>{t("settings")}</button>
        </p>
      {/each}
    </div>
  </section>
{:else}
  <section class="card empty">
    <div class="drop-icon"><Music size={28} /></div>
    <div class="text">
      <span class="heading">{t("loadAudio")}</span>
      <span class="hint">{t("loadAudioHint")}</span>
    </div>
    <div class="choices">
      <button class="primary choose" onclick={() => openSong()}>{t("chooseFile")}</button>
      <button class="choose open-folder" onclick={() => void openFolder()}>
        <Folder size={16} />
        {t("openFolder")}
      </button>
    </div>
  </section>
{/if}

<style>
  .card {
    display: flex;
    flex-wrap: wrap;
    gap: 16px;
    margin: 0.75rem 1rem 0;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
  }

  .card.empty {
    align-items: center;
    justify-content: center;
    gap: 20px;
    box-sizing: border-box;
    min-height: 150px;
    padding: 20px;
    border: 2px dashed var(--accent);
    background: var(--accent-soft);
  }

  .drop-icon {
    display: grid;
    flex-shrink: 0;
    place-items: center;
    width: 64px;
    height: 64px;
    border-radius: 50%;
    background: var(--accent);
    color: var(--on-accent);
  }

  .file {
    display: flex;
    flex: 0 1 230px;
    flex-direction: column;
    gap: 10px;
    min-width: 0;
  }

  .about {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  img,
  .no-cover {
    flex-shrink: 0;
    width: 56px;
    height: 56px;
    border-radius: var(--radius);
  }

  img {
    object-fit: cover;
  }

  .no-cover {
    display: grid;
    place-items: center;
    background: var(--accent-soft);
    color: var(--accent);
  }

  .names {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .name,
  .detail {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .name {
    font-weight: 600;
  }

  .detail {
    color: var(--muted);
    font-size: 12px;
  }

  .actions {
    display: flex;
    gap: 6px;
  }

  .change {
    flex: 1;
  }

  .close {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    padding: 0;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .heading {
    font-size: 20px;
    font-weight: 700;
  }

  .hint {
    color: var(--muted);
    font-size: 12px;
  }

  .choices {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .choose {
    height: 42px;
    padding: 0 20px;
    font-size: 15px;
  }

  .open-folder {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    border-color: var(--accent);
    color: var(--accent);
  }

  .fields {
    display: grid;
    flex: 999 1 480px;
    grid-template-columns: repeat(auto-fit, minmax(190px, 1fr));
    gap: 10px 12px;
    min-width: 0;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  label.wide {
    grid-column: span 2;
  }

  .label {
    display: flex;
    justify-content: space-between;
    color: var(--muted);
    font-size: 12px;
  }

  code {
    color: var(--faint);
    font-family: var(--font-mono);
  }

  .tags-off {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--muted);
    font-size: 13px;
  }

  .link {
    padding: 0;
    border: none;
    background: transparent;
    color: var(--accent);
    font: inherit;
    text-decoration: underline;
  }

  input {
    height: 32px;
    padding: 0 10px;
    border: 1px solid var(--border);
    border-radius: var(--radius-small);
    background: var(--background);
    color: var(--text);
    font: inherit;
  }

  input:focus {
    border-color: var(--accent);
    outline: none;
  }
</style>
