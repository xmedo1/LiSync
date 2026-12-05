<script lang="ts">
  import Controls from "#lib/Controls.svelte";
  import LyricsList from "#lib/LyricsList.svelte";
  import { save, sync, updatePosition } from "#lib/app.svelte.js";

  $effect(() => {
    const timer = setInterval(updatePosition, 100);
    return () => clearInterval(timer);
  });

  function onKeyDown(event: KeyboardEvent) {
    if (event.repeat) {
      return;
    }
    if (event.key === "Enter") {
      event.preventDefault();
      sync("stamp");
    } else if (event.key === "Backspace") {
      event.preventDefault();
      sync("unstamp");
    } else if (event.key === "s" && event.ctrlKey) {
      event.preventDefault();
      save();
    }
  }
</script>

<svelte:window onkeydown={onKeyDown} />

<main>
  <h1>LiSync</h1>
  <Controls />
  <p>Enter: set the time of the bold line | Backspace: take the last time back | Ctrl+S: save</p>
  <LyricsList />
</main>
