<script lang="ts">
  import { app, tr, toggleRecord, togglePlay } from "../app.svelte";

  const recording = $derived(app.snapshot.mode === "recording");
  const playing = $derived(app.snapshot.mode === "playing");
</script>

<div class="panel transport">
  <button class="record" disabled={playing || app.snapshot.selected === null} onclick={toggleRecord}>
    {recording ? `■ ${tr("stopRecord")} · ${(app.snapshot.recordMs / 1000).toFixed(1)} s` : `● ${tr("record")}`}
  </button>
  <button disabled={recording || (!playing && (!app.current || !app.snapshot.driverOk))} onclick={togglePlay}>
    {playing ? `■ ${tr("stop")}` : `▶ ${tr("play")}`}
  </button>
  <span class="spacer"></span>
  <label><input type="radio" bind:group={app.forever} value={true} /> {tr("forever")}</label>
  <label>
    <input type="radio" bind:group={app.forever} value={false} />
    <input type="number" min="1" max="999" bind:value={app.times} onfocus={() => (app.forever = false)} />
    {tr("times")}
  </label>
  <label class="speed">
    {tr("speed")}
    <select bind:value={app.speed}>
      {#each [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4] as s (s)}
        <option value={s}>{s}×</option>
      {/each}
    </select>
  </label>
</div>

<style>
  .transport {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 10px;
  }
  .record {
    color: var(--danger);
    font-weight: 600;
  }
  .spacer {
    flex: 1;
  }
  label {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  input[type="number"] {
    width: 68px;
    padding: 4px 8px;
  }
</style>
