<script lang="ts">
  import Controls from "#lib/Controls.svelte";
  import LyricsList from "#lib/LyricsList.svelte";
  import SyncProgress from "#lib/SyncProgress.svelte";
</script>

<section>
  <div class="tools">
    <SyncProgress />
    <Controls />
  </div>
  <LyricsList />
</section>

<style>
  section {
    display: flex;
    flex: 1;
    flex-direction: column;
    box-sizing: border-box;
    width: 100%;
    max-width: 960px;
    min-height: 0;
    margin: 0 auto;
  }

  .tools {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0.75rem 1rem;
  }
</style>
