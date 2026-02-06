<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import type { SystemSnapshot } from '$lib/types';
  import ProcessTable from '$lib/components/ProcessTable.svelte';

  let processes: SystemSnapshot['processes'] = $state([]);

  async function fetchData() {
    try {
      const data = await invoke<SystemSnapshot>('get_system_info');
      processes = data.processes;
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
  <ProcessTable {processes} />
</div>

<style>
  .container {
    padding: 16px;
  }
</style>
