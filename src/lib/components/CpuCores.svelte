<script lang="ts">
  import ProgressBar from './ProgressBar.svelte';

  let { cores }: { cores: number[] } = $props();
</script>

<div class="card">
  <h2 class="card-title">CPU Cores</h2>
  <div class="cores-grid">
    {#each cores as usage, i}
      <ProgressBar value={usage} label="Core {i}" detail="{usage.toFixed(0)}%" />
    {/each}
  </div>
</div>

<style>
  .card {
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 16px 20px;
  }

  .card-title {
    font-size: 0.85rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
    margin: 0 0 12px;
  }

  .cores-grid {
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-height: 280px;
    overflow-y: auto;
  }
</style>
