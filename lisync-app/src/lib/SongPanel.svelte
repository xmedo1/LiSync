<script lang="ts">
  import { Music, X } from "@lucide/svelte";
  import {
    app,
    closeSong,
    openSettings,
    openSong,
    setDetails,
    settings,
    type Details,
    type FileInfo,
  } from "#lib/app.svelte.js";

  type Field = { key: keyof Details; label: string; tag: string; placeholder?: string; wide?: boolean };

  const fields: Field[] = [
    { key: "title", label: "Title", tag: "[ti]" },
    {
      key: "artist",
      label: "Artist",
      tag: "[ar]",
      placeholder: "Several? Separate with commas",
      wide: true,
    },
    { key: "album", label: "Album", tag: "[al]" },
    { key: "lyricist", label: "Lyrics by", tag: "[au]", placeholder: "Songwriter (optional)" },
    { key: "syncedBy", label: "Synced by", tag: "[by]", placeholder: "Your name" },
  ];

  const shownFields = $derived(
    settings.headerTags.enabled ? fields.filter((field) => settings.headerTags[field.key]) : [],
  );

  function kilohertz(hz: number) {
    return `${Number((hz / 1000).toFixed(1))} kHz`;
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
      parts.push("mono");
    } else if (file.channels === 2) {
      parts.push("stereo");
    } else if (file.channels !== null) {
      parts.push(`${file.channels} channels`);
    }
    if (file.size !== null) {
      parts.push(`${(file.size / 1_000_000).toFixed(1)} MB`);
    }
    if (length !== null) {
      parts.push(length.split(".")[0]);
    }
    return parts.join(" · ");
  }

  function onFieldChange(event: Event & { currentTarget: HTMLInputElement }, key: keyof Details) {
    setDetails({ ...app.lyrics.details, [key]: event.currentTarget.value });
  }
</script>

{#if app.song}
  <section class="card">
    <div class="file">
      <div class="about">
        {#if app.cover}
          <img src={app.cover} alt="Album art" />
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
        <button class="change" onclick={() => openSong()}>Change file...</button>
        <button
          class="close"
          aria-label="Close the audio file"
          title="Close the audio file (the lyrics stay)"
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
            {field.label}
            <code>{field.tag}</code>
          </span>
          <input
            spellcheck="false"
            value={app.lyrics.details[field.key]}
            placeholder={field.placeholder}
            onchange={(event) => onFieldChange(event, field.key)}
          />
        </label>
      {:else}
        <p class="tags-off">
          {settings.headerTags.enabled
            ? "All song tags are turned off."
            : "Tags are off - the LRC file will have only the lyrics."}
          <button class="link" onclick={() => openSettings("lrc")}>Settings</button>
        </p>
      {/each}
    </div>
  </section>
{:else}
  <section class="card empty">
    <div class="drop-icon"><Music size={28} /></div>
    <div class="text">
      <span class="heading">Load an audio file</span>
      <span class="hint">MP3, FLAC, OGG, WAV or M4A - or drop it anywhere on this window</span>
    </div>
    <button class="primary choose" onclick={() => openSong()}>Choose file...</button>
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

  .choose {
    height: 42px;
    padding: 0 20px;
    font-size: 15px;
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

  input::placeholder {
    color: var(--faint);
  }

  input:focus {
    border-color: var(--accent);
    outline: none;
  }
</style>