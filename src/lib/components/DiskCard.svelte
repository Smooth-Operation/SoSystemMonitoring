<script lang="ts">
  import type { DiskInfo } from '$lib/types';
  import { formatBytes } from '$lib/utils';
  import ProgressBar from './ProgressBar.svelte';
  import RingGauge from './RingGauge.svelte';

  let { disks, compact = false }: { disks: DiskInfo[]; compact?: boolean } = $props();

  const primary = $derived(disks[0]);
  const primaryPct = $derived(primary && primary.total > 0 ? (primary.used / primary.total) * 100 : 0);
</script>

{#if compact}
  <div class="card compact-card">
    {#if primary}
      <div class="compact-gauge">
        <RingGauge value={primaryPct} label="disk" size={90} stroke={8} />
        <span class="compact-sub">{formatBytes(primary.used)} / {formatBytes(primary.total)}</span>
      </div>
    {:else}
      <span class="empty">No disks</span>
    {/if}
  </div>
{:else}
  <div class="card">
    <h2 class="card-title">Disks</h2>
    <div class="disk-list">
      {#each disks as disk}
        {@const pct = disk.total > 0 ? (disk.used / disk.total) * 100 : 0}
        <ProgressBar
          value={pct}
          label="{disk.mount} ({disk.fs})"
          detail="{formatBytes(disk.used)} / {formatBytes(disk.total)}"
        />
      {/each}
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

  .disk-list {
    display: flex;
    flex-direction: column;
    gap: 10px;
    max-height: 280px;
    overflow-y: auto;
  }

  .empty {
    font-size: 0.8rem;
    color: var(--text-secondary);
  }
</style>
