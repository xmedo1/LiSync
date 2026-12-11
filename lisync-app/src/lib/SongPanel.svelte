<script lang="ts">
  import { Music } from "@lucide/svelte";
  import {
    app,
    openSettings,
    openSong,
    setDetails,
    settings,
    type Details,
  } from "#lib/app.svelte.js";

  const fields: { key: keyof Details; label: string; tag: string; placeholder?: string }[] = [
    { key: "title", label: "Title", tag: "[ti]" },
    { key: "artist", label: "Artist", tag: "[ar]" },
    { key: "album", label: "Album", tag: "[al]" },
    { key: "lyricist", label: "Lyrics by", tag: "[au]", placeholder: "Songwriter (optional)" },
    { key: "syncedBy", label: "Synced by", tag: "[by]", placeholder: "Your name" },
  ];

  const shownFields = $derived(
    settings.headerTags.enabled ? fields.filter((field) => settings.headerTags[field.key]) : [],
  );

  function onFieldChange(event: Event & { currentTarget: HTMLInputElement }, key: keyof Details) {
    setDetails({ ...app.lyrics.details, [key]: event.currentTarget.value });
  }
</script>

{#if app.song}
  <section class="card">
    <div class="file">
      {#if app.cover}
        <img src={app.cover} alt="" />
      {:else}
        <div class="no-cover"><Music /></div>
      {/if}
      <span class="name" title={app.song}>{app.song}</span>
      <button onclick={() => openSong()}>Change file...</button>
    </div>
    <div class="fields">
      {#each shownFields as field (field.key)}
        <label>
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
    flex-direction: column;
    gap: 14px;
    margin: 0.75rem 1rem 0;
    padding: 14px 16px;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    background: var(--surface);
  }

  .card.empty {
    flex-flow: row wrap;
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
    align-items: center;
    gap: 12px;
  }

  img,
  .no-cover {
    flex-shrink: 0;
    width: 44px;
    height: 44px;
    border-radius: var(--radius-small);
  }

  img {
    object-fit: cover;
  }

  .no-cover {
    display: grid;
    place-items: center;
    background: var(--surface-2);
    color: var(--muted);
  }

  .name {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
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
    grid-template-columns: repeat(auto-fit, minmax(10rem, 1fr));
    gap: 10px 16px;
  }

  label {
    display: flex;
    flex-direction: column;
    gap: 4px;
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
    padding: 6px 8px;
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