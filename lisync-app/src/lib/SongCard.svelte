<script lang="ts">
  import { Music } from "@lucide/svelte";
  import { app } from "#lib/app.svelte.js";
  import { t } from "#lib/i18n/index.svelte.js";
</script>

<div class="card" title={app.song}>
  {#if app.cover}
    <img src={app.cover} alt="" />
  {:else}
    <div class="no-cover"><Music /></div>
  {/if}
  <div class="text">
    <span class="title">{app.title ?? t("unknownTitle")}</span>
    <span class="artist">{app.artist ?? t("unknownArtist")}</span>
  </div>
</div>

<style>
  .card {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 0.6rem;
    min-width: 0;
  }

  img,
  .no-cover {
    flex-shrink: 0;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 0.4rem;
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

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .title,
  .artist {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-weight: 600;
  }

  .artist {
    color: var(--muted);
    font-size: 0.9rem;
  }
</style>
