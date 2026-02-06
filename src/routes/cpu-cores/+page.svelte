<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { SystemSnapshot } from '$lib/types';
  import CpuCores from '$lib/components/CpuCores.svelte';

  let cores: number[] = $state([]);
  let brand: string = $state('');
  let coreCount: number = $state(0);

  async function fetchData() {
    try {
      const data = await invoke<SystemSnapshot>('get_system_info');
      cores = data.cpu.per_core_usage;
      brand = data.cpu.brand;
      coreCount = data.cpu.core_count;
    } catch {
      // ignore transient errors
    }
  }

  $effect(() => {
    fetchData();
    const id = setInterval(fetchData, 1500);
    return () => clearInterval(id);
  });
</script>

<div class="container">
  <header class="cpu-header">
    <h1 class="cpu-brand">{brand}</h1>
    <span class="core-count">{coreCount} cores</span>
  </header>
  <CpuCores {cores} />
</div>

<style>
  .container {
    padding: 16px;
  }

  .cpu-header {
    display: flex;
    align-items: baseline;
    gap: 10px;
    margin-bottom: 12px;
  }

  .cpu-brand {
    font-size: 0.9rem;
    font-weight: 600;
    color: var(--text-primary);
    margin: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .core-count {
    font-size: 0.75rem;
    color: var(--text-secondary);
    flex-shrink: 0;
  }
</style>
