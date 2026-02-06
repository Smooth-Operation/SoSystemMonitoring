<script lang="ts">
  import type { CpuInfo } from '$lib/types';
  import RingGauge from './RingGauge.svelte';

  let { cpu, compact = false }: { cpu: CpuInfo; compact?: boolean } = $props();
</script>

{#if compact}
  <div class="compact-gauge">
    <RingGauge value={cpu.overall_usage} label="cpu" size={90} stroke={8} />
    <span class="compact-sub">{cpu.core_count} cores</span>
  </div>
{:else}
  <div class="card">
    <h2 class="card-title">CPU</h2>
    <div class="card-body">
      <RingGauge value={cpu.overall_usage} label="usage" />
      <div class="cpu-details">
        <div class="detail-row">
          <span class="detail-label">Brand</span>
          <span class="detail-value">{cpu.brand}</span>
        </div>
        <div class="detail-row">
          <span class="detail-label">Cores</span>
          <span class="detail-value">{cpu.core_count}</span>
        </div>
      </div>
    </div>
  </div>
{/if}

<style>
  .compact-gauge {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }

  .compact-sub {
    font-size: 0.7rem;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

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

  .card-body {
    display: flex;
    align-items: center;
    gap: 20px;
  }

  .cpu-details {
    display: flex;
    flex-direction: column;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }

  .detail-row {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .detail-label {
    font-size: 0.7rem;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }

  .detail-value {
    font-size: 0.85rem;
    color: var(--text-primary);
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
