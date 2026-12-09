<script lang="ts">
  import { Music } from "@lucide/svelte";
  import { app } from "#lib/app.svelte.js";
</script>

<div class="card" title={app.song}>
  {#if app.cover}
    <img src={app.cover} alt="" />
  {:else}
    <div class="no-cover"><Music /></div>
  {/if}
  {#if app.song}
    <div class="text">
      <span class="title">{app.title ?? app.song}</span>
      {#if app.artist}
        <span class="artist">{app.artist}</span>
      {/if}
    </div>
  {:else}
    <span class="empty">No song open</span>
  {/if}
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
    background: var(--background);
    color: var(--muted);
  }

  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  .title,
  .artist,
  .empty {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-weight: 600;
  }

  .artist,
  .empty {
    color: var(--muted);
    font-size: 0.9rem;
  }
</style>