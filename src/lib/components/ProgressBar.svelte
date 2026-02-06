<script lang="ts">
  import { usageColor } from '$lib/utils';

  let { value = 0, label = '', detail = '' }: {
    value: number;
    label?: string;
    detail?: string;
  } = $props();

  const color = $derived(usageColor(value));
</script>

<div class="progress-row">
  {#if label}
    <div class="progress-header">
      <span class="progress-label">{label}</span>
      <span class="progress-detail">{detail}</span>
    </div>
  {/if}
  <div class="progress-track">
    <div
      class="progress-fill"
      style:width="{Math.min(value, 100)}%"
      style:background-color={color}
    ></div>
  </div>
</div>

<style>
  .progress-row {
    width: 100%;
  }

  .progress-header {
    display: flex;
    justify-content: space-between;
    margin-bottom: 4px;
    font-size: 0.75rem;
  }

  .progress-label {
    color: var(--text-primary);
    font-weight: 500;
  }

  .progress-detail {
    color: var(--text-secondary);
  }

  .progress-track {
    width: 100%;
    height: 8px;
    background: var(--surface-2);
    border-radius: 4px;
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 4px;
    transition: width 0.8s ease, background-color 0.8s ease;
  }
</style>
