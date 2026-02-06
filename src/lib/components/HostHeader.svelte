<script lang="ts">
  import type { HostInfo } from '$lib/types';
  import { formatUptime } from '$lib/utils';

  let {
    host,
    compact = false,
    dark = true,
    onToggleTheme,
  }: {
    host: HostInfo;
    compact?: boolean;
    dark?: boolean;
    onToggleTheme?: () => void;
  } = $props();
</script>

{#if compact}
  <header class="host-header compact">
    <div class="host-info-row">
      <span class="hostname-sm">{host.hostname}</span>
      <span class="uptime-sm">Up {formatUptime(host.uptime)}</span>
    </div>
    <div class="header-actions">
      {#if onToggleTheme}
        <button class="theme-toggle" onclick={onToggleTheme} title={dark ? 'Switch to light mode' : 'Switch to dark mode'}>
          {#if dark}
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="5"/><line x1="12" y1="1" x2="12" y2="3"/><line x1="12" y1="21" x2="12" y2="23"/><line x1="4.22" y1="4.22" x2="5.64" y2="5.64"/><line x1="18.36" y1="18.36" x2="19.78" y2="19.78"/><line x1="1" y1="12" x2="3" y2="12"/><line x1="21" y1="12" x2="23" y2="12"/><line x1="4.22" y1="19.78" x2="5.64" y2="18.36"/><line x1="18.36" y1="5.64" x2="19.78" y2="4.22"/></svg>
          {:else}
            <svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg>
          {/if}
        </button>
      {/if}
      <div class="live-dot" title="Live"></div>
    </div>
  </header>
{:else}
  <header class="host-header">
    <div class="host-info">
      <h1 class="hostname">{host.hostname}</h1>
      <div class="host-meta">
        <span>{host.os}</span>
        <span class="sep">|</span>
        <span>Kernel {host.kernel}</span>
        <span class="sep">|</span>
        <span>Up {formatUptime(host.uptime)}</span>
      </div>
    </div>
    <div class="live-dot" title="Live"></div>
  </header>
{/if}

<style>
  .host-header {
    grid-column: 1 / -1;
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 16px 20px;
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 12px;
  }

  .host-header.compact {
    padding: 8px 12px;
  }

  .hostname {
    font-size: 1.25rem;
    font-weight: 700;
    margin: 0;
    color: var(--text-primary);
  }

  .host-meta {
    font-size: 0.8rem;
    color: var(--text-secondary);
    margin-top: 4px;
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
  }

  .sep {
    opacity: 0.4;
  }

  .host-info-row {
    display: flex;
    align-items: center;
    gap: 12px;
    min-width: 0;
  }

  .hostname-sm {
    font-size: 0.95rem;
    font-weight: 700;
    color: var(--text-primary);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .uptime-sm {
    font-size: 0.75rem;
    color: var(--text-secondary);
    white-space: nowrap;
  }

  .header-actions {
    display: flex;
    align-items: center;
    gap: 8px;
    flex-shrink: 0;
  }

  .theme-toggle {
    display: flex;
    align-items: center;
    justify-content: center;
    width: 26px;
    height: 26px;
    border-radius: 6px;
    border: 1px solid var(--border);
    background: var(--surface-2);
    color: var(--text-secondary);
    cursor: pointer;
    transition: color 0.2s, border-color 0.2s;
  }

  .theme-toggle:hover {
    color: var(--text-primary);
    border-color: #58a6ff;
  }

  .live-dot {
    width: 10px;
    height: 10px;
    border-radius: 50%;
    background: #3fb950;
    box-shadow: 0 0 8px #3fb95088;
    animation: pulse 2s ease-in-out infinite;
    flex-shrink: 0;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.4; }
  }
</style>
