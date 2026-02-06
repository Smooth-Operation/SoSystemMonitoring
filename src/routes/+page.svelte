<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { WebviewWindow } from '@tauri-apps/api/webviewWindow';
  import type { SystemSnapshot } from '$lib/types';
  import HostHeader from '$lib/components/HostHeader.svelte';
  import CpuGauge from '$lib/components/CpuGauge.svelte';
  import MemoryCard from '$lib/components/MemoryCard.svelte';
  import DiskCard from '$lib/components/DiskCard.svelte';
  import NetworkCard from '$lib/components/NetworkCard.svelte';

  let data: SystemSnapshot | null = $state(null);
  let error: string | null = $state(null);
  let dark: boolean = $state(true);

  function toggleTheme() {
    dark = !dark;
    document.documentElement.setAttribute('data-theme', dark ? 'dark' : 'light');
  }

  async function fetchData() {
    try {
      data = await invoke<SystemSnapshot>('get_system_info');
      error = null;
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    fetchData();
    const id = setInterval(fetchData, 1500);
    return () => clearInterval(id);
  });

  async function openCpuCores() {
    const existing = await WebviewWindow.getByLabel('cpu-cores');
    if (existing) {
      await existing.setFocus();
      return;
    }
    new WebviewWindow('cpu-cores', {
      url: '/cpu-cores',
      title: 'CPU Cores',
      width: 480,
      height: 500,
    });
  }

  async function openProcesses() {
    const existing = await WebviewWindow.getByLabel('processes');
    if (existing) {
      await existing.setFocus();
      return;
    }
    new WebviewWindow('processes', {
      url: '/processes',
      title: 'Top Processes',
      width: 600,
      height: 500,
    });
  }
</script>

{#if error}
  <div class="error">Failed to load system info: {error}</div>
{:else if data}
  <div class="dashboard">
    <HostHeader host={data.host} compact {dark} onToggleTheme={toggleTheme} />

    <button class="gauge-card" onclick={openCpuCores} title="View cores">
      <CpuGauge cpu={data.cpu} compact />
      <span class="view-hint">View cores &rarr;</span>
    </button>

    <MemoryCard memory={data.memory} compact />

    <DiskCard disks={data.disks} compact />
    <NetworkCard networks={data.networks} compact />

    <button class="process-btn" onclick={openProcesses}>
      <span class="btn-icon">&#9776;</span>
      <span class="btn-label">Open Processes</span>
    </button>
  </div>
{:else}
  <div class="loading">Loading system info...</div>
{/if}

<style>
  .dashboard {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 10px;
    padding: 12px;
    max-width: 380px;
    margin: 0 auto;
  }

  .gauge-card {
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px;
    cursor: pointer;
    transition: border-color 0.2s, background 0.2s;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 4px;
    color: inherit;
    font: inherit;
  }

  .gauge-card:hover {
    border-color: #58a6ff;
    background: var(--surface-2);
  }

  .view-hint {
    font-size: 0.65rem;
    color: var(--text-secondary);
    opacity: 0.6;
    transition: opacity 0.2s;
  }

  .gauge-card:hover .view-hint {
    opacity: 1;
    color: #58a6ff;
  }

  .process-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 8px;
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 12px;
    cursor: pointer;
    transition: border-color 0.2s, background 0.2s;
    grid-column: 1 / -1;
    color: inherit;
    font: inherit;
  }

  .process-btn:hover {
    border-color: #58a6ff;
    background: var(--surface-2);
  }

  .btn-icon {
    font-size: 1.2rem;
    color: #58a6ff;
  }

  .btn-label {
    font-size: 0.85rem;
    font-weight: 600;
    color: var(--text-primary);
  }

  .error {
    color: #f85149;
    padding: 40px;
    text-align: center;
    font-size: 0.9rem;
  }

  .loading {
    color: var(--text-secondary);
    padding: 40px;
    text-align: center;
    font-size: 0.9rem;
  }
</style>
