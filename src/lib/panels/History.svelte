<script lang="ts">
  import { app, live, tr, padKind, editRange, undoEdit, LIVE_WINDOW_MS } from "../app.svelte";
  import { inputInfo, lanes, presses } from "../history";

  const isRecording = $derived(app.snapshot.mode === "recording");
  const busy = $derived(isRecording || app.snapshot.mode === "playing");

  const frames = $derived(isRecording ? live.frames : (app.current?.frames ?? []));
  const to = $derived(isRecording ? Math.max(app.snapshot.recordMs, LIVE_WINDOW_MS) : (app.current?.duration_ms ?? 0));
  const from = $derived(isRecording ? to - LIVE_WINDOW_MS : 0);
  const span = $derived(Math.max(1, to - from));
  const rows = $derived(lanes(frames, isRecording ? app.snapshot.recordMs : to));
  const chips = $derived(presses(frames).slice(-14));

  let editing = $state(false);
  let start = $state(0);
  let end = $state(0);
  // Profil ya da süre değişince seçim tamamına döner.
  $effect(() => {
    end = app.current?.duration_ms ?? 0;
    start = 0;
  });

  const percent = (ms: number) => `${Math.min(100, Math.max(0, ((ms - from) / span) * 100))}%`;
  const width = (a: number, b: number) => `${Math.max(0.5, ((b - Math.max(a, from)) / span) * 100)}%`;
  const seconds = (ms: number) => `${(ms / 1000).toFixed(2)} s`;
  const selection = $derived(Math.max(0, end - start));
  const partial = $derived(selection > 0 && selection < (app.current?.duration_ms ?? 0));
</script>

<section class="card">
  <div class="head">
    <span class="label">{tr("history")}</span>
    <div class="chips">
      {#each chips as id, i (i)}
        {const info = $derived(inputInfo(id, padKind()))}
        <span class="chip" style:--c={info.color}>{info.label}</span>
      {/each}
    </div>
    {#if app.current && !isRecording}
      <button class={["btn", "small", { on: editing }]} onclick={() => (editing = !editing)}>{tr("edit")}</button>
    {/if}
  </div>

  <div class="lanes">
    {#each rows as row (row.id)}
      {const info = $derived(inputInfo(row.id, padKind()))}
      <div class="lane" style:--c={info.color}>
        <span>{info.label}</span>
        <div class="track">
          {#each row.spans.filter((s) => s.end >= from) as s (s.start)}
            <i style:left={percent(s.start)} style:width={width(s.start, s.end)}></i>
          {/each}
          {#if editing && !isRecording}
            <em style:left={percent(start)} style:width={width(start, end)}></em>
          {/if}
        </div>
      </div>
    {:else}
      <p class="muted">{tr("historyEmpty")}</p>
    {/each}
  </div>

  {#if editing && app.current && !isRecording}
    <div class="edit">
      <label>{tr("from")} <input type="range" min="0" max={to} bind:value={start} /> <span>{seconds(start)}</span></label>
      <label>{tr("to")} <input type="range" min="0" max={to} bind:value={end} /> <span>{seconds(end)}</span></label>
      <button class="btn small" disabled={busy || !partial} onclick={() => editRange("keep", start, end)}>{tr("keep")}</button>
      <button class="btn small" disabled={busy || !partial} onclick={() => editRange("cut", start, end)}>{tr("cut")}</button>
      <button class="btn small" disabled={busy || !app.undo} onclick={undoEdit}>{tr("undo")}</button>
    </div>
  {/if}
</section>

<style>
  section {
    padding-block: 12px;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 14px;
    min-height: 32px;
  }
  .chips {
    display: flex;
    flex: 1;
    justify-content: flex-end;
    gap: 5px;
    overflow: hidden;
  }
  .chip {
    min-width: 28px;
    height: 24px;
    flex: none;
    display: grid;
    place-items: center;
    padding: 0 7px;
    border-radius: 7px;
    font-size: 12px;
    font-weight: 600;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 16%, transparent);
    border: 1px solid color-mix(in srgb, var(--c) 40%, transparent);
  }
  :global([data-theme="light"]) .chip,
  :global([data-theme="light"]) .lane > span {
    color: color-mix(in srgb, var(--c) 60%, #000);
  }
  .btn.on {
    background: var(--raise);
  }
  .lanes {
    margin-top: 8px;
    /* Satırlar arttıkça uzar; sığmazsa çubuk göstermeden kayar. */
    min-height: 112px;
    max-height: 32vh;
    overflow: hidden auto;
    scrollbar-width: none;
  }
  .lane {
    display: grid;
    grid-template-columns: 52px minmax(0, 1fr);
    align-items: center;
    height: 18px;
  }
  .lane > span {
    font-size: 11.5px;
    font-weight: 600;
    color: var(--c);
  }
  .track {
    position: relative;
    height: 100%;
    border-top: 1px solid var(--border);
  }
  i {
    position: absolute;
    top: 5px;
    height: 7px;
    border-radius: 4px;
    background: var(--c);
  }
  em {
    position: absolute;
    inset-block: 0;
    background: color-mix(in srgb, var(--warn) 18%, transparent);
  }
  .edit {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
    margin-top: 10px;
    font-size: 13px;
    color: var(--muted);
  }
  .edit label {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 210px;
  }
</style>
