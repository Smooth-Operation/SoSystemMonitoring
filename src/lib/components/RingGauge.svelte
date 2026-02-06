<script lang="ts">
  import { usageColor } from '$lib/utils';

  let { value = 0, size = 120, stroke = 10, label = '' }: {
    value: number;
    size?: number;
    stroke?: number;
    label?: string;
  } = $props();

  const radius = $derived((size - stroke) / 2);
  const circumference = $derived(2 * Math.PI * radius);
  const offset = $derived(circumference - (value / 100) * circumference);
  const color = $derived(usageColor(value));
</script>

<div class="ring-gauge" style:width="{size}px" style:height="{size}px">
  <svg width={size} height={size}>
    <circle
      cx={size / 2}
      cy={size / 2}
      r={radius}
      fill="none"
      stroke="var(--surface-2)"
      stroke-width={stroke}
    />
    <circle
      cx={size / 2}
      cy={size / 2}
      r={radius}
      fill="none"
      stroke={color}
      stroke-width={stroke}
      stroke-linecap="round"
      stroke-dasharray={circumference}
      stroke-dashoffset={offset}
      transform="rotate(-90 {size / 2} {size / 2})"
      class="value-ring"
    />
  </svg>
  <div class="ring-text">
    <span class="ring-value">{value.toFixed(0)}%</span>
    {#if label}
      <span class="ring-label">{label}</span>
    {/if}
  </div>
</div>

<style>
  .ring-gauge {
    position: relative;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }

  .value-ring {
    transition: stroke-dashoffset 0.8s ease, stroke 0.8s ease;
  }

  .ring-text {
    position: absolute;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 2px;
  }

  .ring-value {
    font-size: 1.25rem;
    font-weight: 700;
    color: var(--text-primary);
  }

  .ring-label {
    font-size: 0.65rem;
    color: var(--text-secondary);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }
</style>
