<script lang="ts">
  import { app, call, openLyrics, openSong, save } from "#lib/app.svelte.js";
</script>

<button onclick={openSong}>Open song</button>
<button onclick={openLyrics}>Open lyrics</button>

{#if app.song}
  <p>{app.song}</p>
  <p>{app.position}</p>
  <button onclick={() => call("seek_step", { forward: false })}>-5 s</button>
  <button onclick={() => call("toggle_pause")}>Play / Pause</button>
  <button onclick={() => call("seek_step", { forward: true })}>+5 s</button>
  <button onclick={save}>Save LRC</button>
{/if}

{#if app.saved}
  <p>{app.saved}</p>
{/if}

{#if app.error}
  <p>{app.error}</p>
{/if}