<script lang="ts">
  import icon from "../../app-icon.svg?raw";

  let { size = 28 }: { size?: number } = $props();

  const svg = icon
    .replaceAll("#34d399", "var(--logo-light)")
    .replaceAll("#047857", "var(--logo-dark)")
    .replaceAll("#064e3b", "var(--logo-ink)");
</script>

<span class="logo" style:width="{size}px" style:height="{size}px" aria-hidden="true">
  <!-- eslint-disable-next-line svelte/no-at-html-tags -- our own app-icon.svg, not text from outside -->
  {@html svg}
</span>

<style>
  .logo {
    display: block;
    flex-shrink: 0;
  }

  .logo :global(svg) {
    display: block;
    width: 100%;
    height: 100%;
  }
</style>
