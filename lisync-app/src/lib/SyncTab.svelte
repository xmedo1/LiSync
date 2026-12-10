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
    min-height: 0;
  }

  .tools {
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 0.75rem 1rem;
    border-bottom: 1px solid var(--border);
  }
</style>