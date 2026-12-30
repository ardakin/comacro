<script lang="ts">
  import { app, tr, editRange, undoEdit } from "../app.svelte";

  let start = $state(0);
  let end = $state(0);

  const duration = $derived(app.current?.duration_ms ?? 0);
  const busy = $derived(app.snapshot.mode === "playing" || app.snapshot.mode === "recording");

  // Profil ya da süre değişince seçim tamamına döner.
  $effect(() => {
    void app.current;
    start = 0;
    end = duration;
  });

  /** Girdi değişimlerinin olduğu yerler; boş durumlar çizilmez. */
  const bars = $derived.by(() => {
    const frames = app.current?.frames ?? [];
    return frames.flatMap((f, i) => {
      const s = f.state;
      const active = s.buttons || s.lt || s.rt || Math.abs(s.lx) + Math.abs(s.ly) + Math.abs(s.rx) + Math.abs(s.ry);
      const next = frames[i + 1]?.t_ms ?? duration;
      return active ? [{ x: f.t_ms, w: Math.max(next - f.t_ms, duration / 400) }] : [];
    });
  });

  const seconds = (ms: number) => `${(ms / 1000).toFixed(2)} s`;
  const selection = $derived(Math.max(0, end - start));
</script>

<div class="panel">
  <h2>{tr("timeline")}</h2>
  {#if app.current}
    <svg viewBox="0 0 {duration} 10" preserveAspectRatio="none" aria-hidden="true">
      {#each bars as bar, i (i)}
        <rect class="bar" x={bar.x} y="0" width={bar.w} height="10" />
      {/each}
      <rect class="range" x={start} y="0" width={selection} height="10" />
    </svg>
    <div class="ranges">
      <label>{tr("from")} <input type="range" min="0" max={duration} bind:value={start} /> <span>{seconds(start)}</span></label>
      <label>{tr("to")} <input type="range" min="0" max={duration} bind:value={end} /> <span>{seconds(end)}</span></label>
    </div>
    <div class="actions">
      <button
        disabled={busy || selection === 0 || selection === duration}
        onclick={() => editRange("keep", start, end)}>{tr("keep")}</button
      >
      <button
        disabled={busy || selection === 0 || selection === duration}
        onclick={() => editRange("cut", start, end)}>{tr("cut")}</button
      >
      <button disabled={busy || !app.undo} onclick={undoEdit}>{tr("undo")}</button>
    </div>
  {:else}
    <p class="muted">{tr("noMacro")}</p>
  {/if}
</div>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  svg {
    width: 100%;
    height: 30px;
    background: var(--control);
    border-radius: 6px;
  }
  .bar {
    fill: color-mix(in srgb, var(--accent) 70%, transparent);
  }
  .range {
    fill: color-mix(in srgb, var(--warn) 25%, transparent);
  }
  .ranges {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 14px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 8px;
    white-space: nowrap;
  }
  .actions {
    display: flex;
    gap: 8px;
  }
</style>
