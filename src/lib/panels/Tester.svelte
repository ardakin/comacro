<script lang="ts">
  import { untrack } from "svelte";
  import { app, guard, pad, padKind, tr } from "../app.svelte";
  import { send } from "../api";
  import { circularity, emptyEdges, sweep } from "../circle";
  import { active, inputInfo, INPUTS, type InputId } from "../history";
  import Icon from "../Icon.svelte";
  import Pad from "../pads/Pad.svelte";
  import Scope from "../Scope.svelte";

  const FULL = 32767;
  const buttons = INPUTS.filter((id) => !["lstick", "rstick", "lt", "rt"].includes(id));
  const sticks = [
    { label: "leftStick", x: "lx", y: "ly", id: "lstick" },
    { label: "rightStick", x: "rx", y: "ry", id: "rstick" },
  ] as const;

  const raw = $derived(app.snapshot.raw);
  let tested = $state.raw<InputId[]>([]);
  /** Stick başına toplanan kenar; test kapalıyken null. */
  let edges = $state.raw<(number[] | null)[]>([null, null]);

  $effect(() => {
    const s = raw;
    untrack(() => {
      const fresh = INPUTS.filter((id) => !tested.includes(id) && active(s, id));
      if (fresh.length) tested = [...tested, ...fresh];
      const next = edges.map((e, i) => e && sweep(e, s[sticks[i]!.x] / FULL, s[sticks[i]!.y] / FULL));
      if (next.some((e, i) => e !== edges[i])) edges = next;
    });
  });

  // Başka kumandanın sonuçları karışmasın. `$derived`: her karede değil, yalnız seçim değişince.
  const selected = $derived(app.snapshot.selected);
  $effect(() => {
    void selected;
    reset();
  });

  function reset() {
    tested = [];
    edges = [null, null];
  }

  const rumble = (low: number, high: number) => guard(() => send({ type: "rumble", low, high, ms: 400 }));
</script>

<div class="page">
  <header>
    <div>
      <h1>{pad()?.name ?? tr("noPad")}</h1>
      <p class="muted">{tr("testHint")}</p>
    </div>
    <span class="muted num">{tr("testedCount", { n: tested.length, all: INPUTS.length })}</span>
    <button class="btn small" disabled={!tested.length} onclick={reset}>{tr("reset")}</button>
  </header>

  <div class="columns">
    <div class="main">
      <div class="art"><Pad kind={padKind()} state={raw} /></div>

      <section class="buttons" aria-label={tr("buttons")}>
        {#each buttons as id (id)}
          {const info = $derived(inputInfo(id, padKind()))}
          <div class={["key", { on: active(raw, id) }]} style:--c={info.color}>
            <span>{info.label}</span>
            {#if tested.includes(id)}<Icon name="check" size={14} />{/if}
          </div>
        {/each}
      </section>
    </div>

    <div class="side">
      {#each sticks as stick, i (stick.id)}
        {const x = $derived(raw[stick.x] / FULL)}
        {const y = $derived(raw[stick.y] / FULL)}
        {const test = $derived(edges[i])}
        {const result = $derived(test ? circularity(test) : null)}
        <section class="card stick">
          <div class="scope"><Scope raw={{ x, y }} edges={test ?? undefined} /></div>
          <div class="info">
            <h2>{tr(stick.label)}</h2>
            <p class="num axes"><span>X {x.toFixed(3)}</span><span>Y {y.toFixed(3)}</span></p>
            {#if result}
              <p class="num" role="status">
                {result.error === null
                  ? tr("circleRun", { n: Math.round(result.coverage * 100) })
                  : tr("circleResult", { n: (result.error * 100).toFixed(1) })}
              </p>
            {/if}
            <button class="btn small" disabled={!pad()} onclick={() => (edges = edges.with(i, emptyEdges()))}>
              {tr(test ? "again" : "circleTest")}
            </button>
          </div>
        </section>
      {/each}

      <section class="card triggers">
        <h2>{tr("triggers")}</h2>
        {#each ["lt", "rt"] as const as id (id)}
          {const info = $derived(inputInfo(id, padKind()))}
          <div class="trigger" style:--c={info.color}>
            <span>{info.label}</span>
            <div class="bar"><i style:width="{(raw[id] / 255) * 100}%"></i></div>
            <b class="num">{(raw[id] / 255).toFixed(2)}</b>
          </div>
        {/each}
      </section>

      <section class="card rumble">
        <h2>{tr("rumble")}</h2>
        <button class="btn small" disabled={!pad()} onclick={() => rumble(0, 0xffff)}>{tr("rumbleLight")}</button>
        <button class="btn small" disabled={!pad()} onclick={() => rumble(0xffff, 0)}>{tr("rumbleStrong")}</button>
      </section>
    </div>
  </div>
</div>

<style>
  .page {
    display: flex;
    flex-direction: column;
    gap: 18px;
    min-height: 100%;
  }
  header {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  header div {
    flex: 1;
    min-width: 0;
  }
  .columns {
    flex: 1;
    display: grid;
    grid-template-columns: minmax(0, 1fr) 350px;
    gap: 24px;
  }
  .main,
  .side {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }
  .art {
    flex: 1;
    min-height: 280px;
    position: relative;
  }
  .art :global(.pad) {
    position: absolute;
    inset: 0;
  }
  .buttons {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(70px, 1fr));
    gap: 8px;
  }
  .key {
    height: 38px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 12px;
    border-radius: 9px;
    font-size: 13px;
    font-weight: 600;
    color: var(--c);
    background: color-mix(in srgb, var(--c) 9%, transparent);
    border: 1px solid color-mix(in srgb, var(--c) 26%, transparent);
  }
  :global([data-theme="light"]) .key:not(.on),
  :global([data-theme="light"]) .trigger > span {
    color: color-mix(in srgb, var(--c) 60%, #000);
  }
  .key.on {
    background: var(--c);
    color: #0a0a0c;
  }
  .stick {
    display: flex;
    gap: 18px;
    align-items: center;
    padding: 12px 16px 12px 12px;
  }
  .scope {
    flex: none;
    width: 142px;
    height: 142px;
  }
  .info {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 8px;
    font-size: 13px;
  }
  .axes {
    display: flex;
    flex-direction: column;
    color: var(--soft);
  }
  .triggers {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .trigger {
    display: grid;
    grid-template-columns: 26px 1fr 34px;
    align-items: center;
    gap: 12px;
    font-size: 13px;
  }
  .trigger > span {
    font-weight: 600;
    color: var(--c);
  }
  .trigger b {
    font-weight: 500;
    text-align: right;
  }
  .bar {
    height: 8px;
    border-radius: 4px;
    background: var(--raise);
    overflow: hidden;
  }
  .bar i {
    display: block;
    height: 100%;
    background: var(--c);
  }
  .rumble {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .rumble h2 {
    flex: 1;
  }
</style>
