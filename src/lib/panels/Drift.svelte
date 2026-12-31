<script lang="ts">
  import { onDestroy } from "svelte";
  import { app, tr, cal, closeWizard, defaultStick, guard, openWizard, pad, setCal } from "../app.svelte";
  import { send } from "../api";
  import Scope from "../Scope.svelte";
  import Wizard from "./Wizard.svelte";

  const FULL = 32767;
  const sides = [
    { key: "left", stick: 0, label: "leftStick", x: "lx", y: "ly" },
    { key: "right", stick: 1, label: "rightStick", x: "rx", y: "ry" },
  ] as const;

  const percent = (v: number) => `${(v * 100).toFixed(1)}%`;
  const axis = (v: number) => (v / FULL).toFixed(3);

  function change(side: "left" | "right", field: "inner" | "outer", value: number) {
    const next = $state.snapshot(cal());
    next[side][field] = value;
    void setCal(next);
  }

  function reset(side: "left" | "right") {
    void setCal({ ...$state.snapshot(cal()), [side]: defaultStick() });
  }

  // Sekmeden çıkınca ölçüm arkada sürmesin.
  onDestroy(() => {
    if (app.wizard) void closeWizard();
  });
</script>

{#if app.wizard}
  <Wizard />
{:else}
  <div class="page">
    <h1>{tr("tabDrift")}</h1>

    <div class="sticks">
      {#each sides as side (side.key)}
        {const stick = $derived(cal()[side.key])}
        {const raw = $derived({ x: app.snapshot.raw[side.x] / FULL, y: app.snapshot.raw[side.y] / FULL })}
        {const out = $derived({ x: app.snapshot.out[side.x] / FULL, y: app.snapshot.out[side.y] / FULL })}
        <section class="card">
          <header>
            <h2>{tr(side.label)}</h2>
            <span class={["state", { done: stick.range }]}>{tr(stick.range ? "calibrated" : "notCalibrated")}</span>
          </header>
          <div class="body">
            <div class="scope"><Scope {raw} {out} cal={stick} /></div>
            <dl class="num">
              <dt><i class="raw"></i>{tr("rawInput")}</dt>
              <dd>{axis(app.snapshot.raw[side.x])}<br />{axis(app.snapshot.raw[side.y])}</dd>
              <dt><i></i>{tr("fixedInput")}</dt>
              <dd>{axis(app.snapshot.out[side.x])}<br />{axis(app.snapshot.out[side.y])}</dd>
            </dl>
          </div>
          <button class="btn primary" disabled={!pad() || app.snapshot.mode === "playing"} onclick={() => openWizard(side.stick)}>
            {tr(stick.range ? "recalibrate" : "calibrate")}
          </button>
          <details>
            <summary>{tr("fineTune")}</summary>
            <label>
              <span>{tr("innerZone")} <b class="num">{percent(stick.inner)}</b></span>
              <input type="range" min="0" max="0.4" step="0.005" disabled={!pad()} value={stick.inner}
                onchange={(e) => change(side.key, "inner", Number(e.currentTarget.value))} />
              <small class="muted">{tr("innerHelp")}</small>
            </label>
            <label>
              <span>{tr("outerZone")} <b class="num">{percent(stick.outer)}</b></span>
              <input type="range" min="0.6" max="1" step="0.005" disabled={!pad()} value={stick.outer}
                onchange={(e) => change(side.key, "outer", Number(e.currentTarget.value))} />
              <small class="muted">{tr("outerHelp")}</small>
            </label>
            <button class="btn small" disabled={!pad()} onclick={() => reset(side.key)}>{tr("reset")}</button>
          </details>
        </section>
      {/each}
    </div>

    <section class="card mode">
      <input
        class="switch"
        type="checkbox"
        id="correction"
        checked={app.snapshot.correction}
        disabled={!app.snapshot.driverOk || !pad()}
        onchange={(e) => {
          const on = e.currentTarget.checked;
          e.currentTarget.checked = app.snapshot.correction;
          void guard(() => send({ type: "correction", on }));
        }}
      />
      <div>
        <label for="correction"><h2>{tr("correction")}</h2></label>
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
      </div>
    </section>

    <section class="how">
      <h2>{tr("howTitle")}</h2>
      <p class="muted">{tr("how1")}</p>
      <p class="muted">{tr("how2")}</p>
      <p class="muted">{tr("how3")}</p>
    </section>
  </div>
{/if}

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 18px;
    max-width: 1040px;
  }
  .sticks {
    display: grid;
    grid-template-columns: 1fr 1fr;
    align-items: start;
    gap: 16px;
  }
  .sticks section {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .state {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
  }
  .state.done {
    color: var(--ok);
  }
  :global([data-theme="light"]) .state.done,
  :global([data-theme="light"]) .ok {
    color: color-mix(in srgb, var(--ok) 55%, #000);
  }
  .body {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
  }
  .scope {
    flex: 1;
    max-width: 230px;
    aspect-ratio: 1;
  }
  dt {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 12.5px;
    color: var(--muted);
  }
  dd {
    margin: 2px 0 14px 15px;
    font-size: 15px;
    font-weight: 500;
    text-align: right;
  }
  dt i {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--accent);
  }
  dt i.raw {
    background: var(--warn);
  }
  summary {
    cursor: pointer;
    color: var(--soft);
    font-size: 13px;
  }
  details label {
    display: block;
    margin: 14px 0;
  }
  details label span {
    display: flex;
    justify-content: space-between;
  }
  details b {
    font-weight: 500;
    color: var(--muted);
  }
  small {
    display: block;
    font-size: 12.5px;
  }
  .mode {
    display: flex;
    gap: 16px;
  }
  .mode div,
  .how {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .ok,
  .warning {
    color: var(--ok);
    font-size: 13px;
  }
  .warning {
    color: var(--warn);
  }
  .how {
    padding: 0 18px;
    max-width: 72ch;
  }
</style>
