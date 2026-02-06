<script lang="ts">
  import type { MemoryInfo } from '$lib/types';
  import { formatBytes } from '$lib/utils';
  import RingGauge from './RingGauge.svelte';
  import ProgressBar from './ProgressBar.svelte';

  let { memory, compact = false }: { memory: MemoryInfo; compact?: boolean } = $props();

  const memPct = $derived(memory.total > 0 ? (memory.used / memory.total) * 100 : 0);
  const swapPct = $derived(memory.swap_total > 0 ? (memory.swap_used / memory.swap_total) * 100 : 0);
</script>

{#if compact}
  <div class="card compact-card">
    <div class="compact-gauge">
      <RingGauge value={memPct} label="ram" size={90} stroke={8} />
      <span class="compact-sub">{formatBytes(memory.used)} / {formatBytes(memory.total)}</span>
    </div>
  </div>
{:else}
  <div class="card">
    <h2 class="card-title">Memory</h2>
    <div class="card-body">
      <RingGauge value={memPct} label="ram" />
      <div class="mem-details">
        <div class="detail-row">
          <span class="detail-label">Used</span>
          <span class="detail-value">{formatBytes(memory.used)} / {formatBytes(memory.total)}</span>
        </div>
        {#if memory.swap_total > 0}
          <div class="swap-section">
            <ProgressBar
              value={swapPct}
              label="Swap"
              detail="{formatBytes(memory.swap_used)} / {formatBytes(memory.swap_total)}"
            />
          </div>
        {/if}
      </div>
    </div>
  </div>
{/if}

<style>
  .card {
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 16px 20px;
  }

  .compact-card {
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 12px;
  }

  .compact-gauge {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }

  .compact-sub {
    font-size: 0.7rem;
    color: var(--text-secondary);
    letter-spacing: 0.04em;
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

  .mem-details {
    display: flex;
    flex-direction: column;
    gap: 12px;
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
  }

  .swap-section {
    width: 100%;
  }
</style>
