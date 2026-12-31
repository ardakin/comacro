<script lang="ts">
  import { outline } from "./circle";
  import type { StickCal } from "./types";

  type Point = { x: number; y: number };
  let { raw, out, cal, edges }: { raw: Point; out?: Point; cal?: StickCal; edges?: number[] } = $props();

  const shape = $derived(edges ? outline(edges, cal?.center_x, cal?.center_y) : cal?.range ? outline(cal.range, cal.center_x, cal.center_y) : "");
</script>

<svg viewBox="-1.2 -1.2 2.4 2.4" aria-hidden="true">
  <circle class="ring" r="1" />
  <path class="axis" d="M-1 0H1M0 -1V1" />
  {#if shape}<polygon class="edge" points={shape} />{/if}
  {#if cal}<circle class="dead" cx={cal.center_x} cy={-cal.center_y} r={cal.inner} />{/if}
  <circle class={["dot", { raw: out }]} cx={raw.x} cy={-raw.y} r={out ? 0.035 : 0.055} />
  {#if out}<circle class="dot" cx={out.x} cy={-out.y} r="0.055" />{/if}
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    height: 100%;
  }
  .ring {
    fill: color-mix(in srgb, var(--raise) 55%, transparent);
    stroke: var(--border-strong);
  }
  .axis {
    stroke: var(--border-strong);
  }
  .ring,
  .axis,
  .edge,
  .dead {
    stroke-width: 1.2px;
    vector-effect: non-scaling-stroke;
  }
  .edge {
    fill: color-mix(in srgb, var(--accent) 10%, transparent);
    stroke: var(--accent);
    stroke-linejoin: round;
  }
  .dead {
    fill: color-mix(in srgb, var(--muted) 22%, transparent);
    stroke: var(--muted);
    stroke-dasharray: 3 3;
  }
  .dot {
    fill: var(--accent);
  }
  .dot.raw {
    fill: var(--warn);
  }
</style>
