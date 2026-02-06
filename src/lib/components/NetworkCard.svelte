<script lang="ts">
  import type { NetworkInfo } from '$lib/types';
  import { formatRate } from '$lib/utils';
  import RingGauge from './RingGauge.svelte';

  let { networks, compact = false }: { networks: NetworkInfo[]; compact?: boolean } = $props();

  const visible = $derived(networks.filter(n => n.received > 0 || n.transmitted > 0));
  const primaryIface = $derived(visible.length > 0
    ? visible.reduce((a, b) => (a.received + a.transmitted) > (b.received + b.transmitted) ? a : b)
    : null
  );
  const totalRate = $derived(primaryIface ? primaryIface.received + primaryIface.transmitted : 0);
  // Log-scale gauge: 0 B/s → 0%, 1 GB/s → 100%
  const activityPct = $derived(totalRate > 0 ? Math.min(100, (Math.log10(totalRate) / 9) * 100) : 0);
</script>

{#if compact}
  <div class="card compact-card">
    {#if primaryIface}
      <div class="compact-gauge">
        <RingGauge value={activityPct} label="net" size={90} stroke={8} />
        <div class="compact-rates">
          <span class="rate down">&darr; {formatRate(primaryIface.received)}</span>
          <span class="rate up">&uarr; {formatRate(primaryIface.transmitted)}</span>
        </div>
      </div>
    {:else}
      <div class="compact-gauge">
        <RingGauge value={0} label="net" size={90} stroke={8} />
        <span class="compact-sub">No activity</span>
      </div>
    {/if}
  </div>
{:else}
  <div class="card">
    <h2 class="card-title">Network</h2>
    <div class="net-list">
      {#each visible as iface}
        <div class="net-row">
          <span class="net-name">{iface.name}</span>
          <div class="net-rates">
            <span class="rate down" title="Received">&darr; {formatRate(iface.received)}</span>
            <span class="rate up" title="Transmitted">&uarr; {formatRate(iface.transmitted)}</span>
          </div>
        </div>
      {/each}
      {#if visible.length === 0}
        <span class="empty">No active interfaces</span>
      {/if}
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

  .compact-rates {
    display: flex;
    gap: 10px;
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

  .net-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: 280px;
    overflow-y: auto;
  }

  .net-row {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 8px 10px;
    background: var(--surface-2);
    border-radius: 8px;
  }

  .net-name {
    font-size: 0.8rem;
    font-weight: 500;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 40%;
  }

  .net-rates {
    display: flex;
    gap: 12px;
  }

  .rate {
    font-size: 0.7rem;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }

  .rate.down {
    color: #58a6ff;
  }

  .rate.up {
    color: #3fb950;
  }

  .empty {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }
</style>
