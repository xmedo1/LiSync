<script lang="ts">
  import { keyLabels, keysOf, type Action } from "#lib/shortcuts.js";

  let { action }: { action: Action } = $props();
</script>

{#each keyLabels(keysOf(action)) as key, index (index)}<kbd>{key}</kbd>{/each}
