<script lang="ts">
  import { Music } from "@lucide/svelte";
  import { app, openSong, setDetails, type Details } from "#lib/app.svelte.js";

  const fields: { key: keyof Details; label: string; tag: string; placeholder?: string }[] = [
    { key: "title", label: "Title", tag: "[ti]" },
    { key: "artist", label: "Artist", tag: "[ar]" },
    { key: "album", label: "Album", tag: "[al]" },
    { key: "lyricist", label: "Lyrics by", tag: "[au]", placeholder: "Songwriter (optional)" },
    { key: "syncedBy", label: "Synced by", tag: "[by]", placeholder: "Your name" },
  ];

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
      {#each fields as field (field.key)}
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
      {/each}
    </div>
  </section>
{:else}
  <section class="card empty">
    <div class="no-cover"><Music /></div>
    <div class="text">
      <span class="heading">Load an audio file</span>
      <span class="hint">MP3, FLAC, OGG, WAV or M4A - or drop it anywhere on this window</span>
    </div>
    <button class="primary" onclick={() => openSong()}>Choose file...</button>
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
    flex-direction: row;
    align-items: center;
    border-style: dashed;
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
    flex: 1;
    flex-direction: column;
    gap: 2px;
  }

  .heading {
    font-weight: 600;
  }

  .hint {
    color: var(--muted);
    font-size: 12px;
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