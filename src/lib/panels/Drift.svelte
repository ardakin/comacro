<script lang="ts">
  import { app, tr, cal, calibrate, defaultStick, guard, pad, padKind, setCal } from "../app.svelte";
  import Pad from "../pads/Pad.svelte";
  import { send } from "../api";

  const sides = [
    { key: "left", stick: 0, label: "leftStick", x: "lx", y: "ly" },
    { key: "right", stick: 1, label: "rightStick", x: "rx", y: "ry" },
  ] as const;

  const percent = (v: number) => `${(v * 100).toFixed(1)}%`;
  const axis = (v: number) => (v / 32767).toFixed(3);

  function change(side: "left" | "right", field: "inner" | "outer", value: number) {
    const next = $state.snapshot(cal());
    next[side][field] = value;
    void setCal(next);
  }

  function reset(side: "left" | "right") {
    const next = $state.snapshot(cal());
    next[side] = defaultStick();
    app.report = null;
    void setCal(next);
  }
</script>

<div class="drift">
  <h1>{tr("tabDrift")}</h1>
  <div class="columns">
    <div class="left">
      <div class="art"><Pad kind={padKind()} state={app.snapshot.out} raw={app.snapshot.raw} /></div>
      <div class="card info">
<label class="toggle">
  <input
    type="checkbox"
    checked={app.snapshot.correction}
    disabled={!app.snapshot.driverOk || !pad()}
    onchange={(e) => {
      const on = e.currentTarget.checked;
      e.currentTarget.checked = app.snapshot.correction;
      void guard(() => send({ type: "correction", on }));
    }}
  />
  <strong>{tr("correction")}</strong>
</label>
<p class="muted">{tr("correctionHint")}</p>
{#if app.snapshot.hidden}
  <p class="ok">{tr("padHidden")}</p>
{:else if !app.snapshot.hideAvailable}
  <p class="warning">{tr("doubleInput")} {tr("hidhideGet")}</p>
{:else if app.snapshot.correction}
  <p class="warning">{tr("notHidden")} {tr("doubleInput")}</p>
{:else}
  <p class="muted">{tr("willHide")}</p>
{/if}
<p class="muted">{tr("rawDot")}</p>

      </div>
    </div>
    <div class="right">
{#each sides as side (side.key)}
  {const stick = $derived(cal()[side.key])}
  <section class="card">
    <h2>{tr(side.label)}</h2>
    <div class="values">
      <span>{axis(app.snapshot.raw[side.x])} , {axis(app.snapshot.raw[side.y])}</span>
      <span>→</span>
      <span class="out">{axis(app.snapshot.out[side.x])} , {axis(app.snapshot.out[side.y])}</span>
    </div>
    <button class="btn small" disabled={!pad() || app.calibration !== null || app.snapshot.mode === "playing"} onclick={() => calibrate(side.stick)}>
      {app.calibration?.stick === side.stick ? tr("hands", { s: app.calibration.left }) : tr("measure")}
    </button>
    {#if app.report?.stick === side.stick}
      {#if app.report.report}
        <p class="muted">
          {tr("measured", {
            offset: (Math.hypot(app.report.report.center_x, app.report.report.center_y) * 100).toFixed(1),
            noise: (app.report.report.noise * 100).toFixed(1),
          })}
        </p>
      {:else}
        <p class="warning">{app.report.error}</p>
      {/if}
    {/if}
    <label>
      {tr("innerZone")} <span>{percent(stick.inner)}</span>
      <input type="range" min="0" max="0.4" step="0.005" disabled={!pad()} value={stick.inner}
        onchange={(e) => change(side.key, "inner", Number(e.currentTarget.value))} />
    </label>
    <label>
      {tr("outerZone")} <span>{percent(stick.outer)}</span>
      <input type="range" min="0.6" max="1" step="0.005" disabled={!pad()} value={stick.outer}
        onchange={(e) => change(side.key, "outer", Number(e.currentTarget.value))} />
    </label>
    <button class="btn small" disabled={!pad()} onclick={() => reset(side.key)}>{tr("reset")}</button>
  </section>
{/each}

    </div>
  </div>
</div>

<style>
  .drift {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 300px;
    gap: 16px;
    align-items: start;
  }
  .left,
  .right {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  .art {
    height: 360px;
  }
  .info {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .toggle {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .ok {
    color: var(--ok);
    font-size: 13px;
  }
  .warning {
    color: var(--warn);
    font-size: 13px;
  }
  .values {
    display: flex;
    gap: 8px;
    font-family: Consolas, monospace;
    font-size: 12px;
  }
  .out {
    color: var(--accent);
  }
  label span {
    float: right;
    color: var(--muted);
  }
</style>
