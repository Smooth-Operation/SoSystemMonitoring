<script lang="ts">
  import type { ProcessInfo } from '$lib/types';
  import { formatBytes } from '$lib/utils';

  let { processes }: { processes: ProcessInfo[] } = $props();
</script>

<div class="card full-width">
  <h2 class="card-title">Top Processes</h2>
  <div class="table-wrap">
    <table>
      <thead>
        <tr>
          <th>PID</th>
          <th>Name</th>
          <th class="num">CPU %</th>
          <th class="num">Memory</th>
        </tr>
      </thead>
      <tbody>
        {#each processes as proc (proc.pid)}
          <tr>
            <td class="pid">{proc.pid}</td>
            <td class="name">{proc.name}</td>
            <td class="num">{proc.cpu_usage.toFixed(1)}</td>
            <td class="num">{formatBytes(proc.memory)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  .card {
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
    padding: 16px 20px;
  }

  .full-width {
    grid-column: 1 / -1;
  }

  .card-title {
    font-size: 0.85rem;
    font-weight: 600;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--text-secondary);
    margin: 0 0 12px;
  }

  .table-wrap {
    overflow-x: auto;
  }

  table {
    width: 100%;
    border-collapse: collapse;
    font-size: 0.8rem;
  }

  th {
    text-align: left;
    color: var(--text-secondary);
    font-weight: 600;
    font-size: 0.7rem;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
  }

  td {
    padding: 6px 10px;
    color: var(--text-primary);
    border-bottom: 1px solid var(--surface-2);
  }

  .num {
    text-align: right;
    font-family: 'SF Mono', 'Fira Code', monospace;
  }

  .pid {
    color: var(--text-secondary);
    font-family: 'SF Mono', 'Fira Code', monospace;
    font-size: 0.75rem;
  }

  .name {
    max-width: 300px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  tr:hover td {
    background: var(--surface-2);
  }
</style>
