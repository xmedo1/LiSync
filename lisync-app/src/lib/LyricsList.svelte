<script lang="ts">
  import { app } from "#lib/app.svelte.js";
</script>

<ol>
  {#each app.lyrics.lines as line, index}
    <li class:next={index === app.lyrics.next}>
      {line.time ?? "--:--.--"}
      {line.text}
    </li>
  {/each}
</ol>

<style>
  .next {
    font-weight: bold;
  }
</style>