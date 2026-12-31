<script lang="ts">
  import { app, tr, calibrate, closeWizard, openWizard, saveCalibration } from "../app.svelte";
  import { emptyEdges, health } from "../circle";
  import Icon from "../Icon.svelte";
  import Scope from "../Scope.svelte";

  const FULL = 32767;
  const steps = [
    { id: "rest", title: "stepRest", text: "restText", why: "restWhy" },
    { id: "release", title: "stepRelease", text: "releaseText", why: "releaseWhy" },
    { id: "range", title: "stepRange", text: "rangeText", why: "rangeWhy" },
  ] as const;
  const verdict = { good: "healthGood", light: "healthLight", worn: "healthWorn" } as const;
  /** Rust `released` sırası: sağ, yukarı, sol, aşağı. */
  const arrows = [0, -90, 180, 90];

  const wizard = $derived(app.wizard!);
  const left = $derived(wizard.stick === 0);
  const run = $derived(app.snapshot.calibration);
  const report = $derived(app.result?.report);
  const at = $derived(report ? steps.length : wizard.started && !wizard.stopped ? steps.findIndex((s) => s.id === (run?.step ?? "rest")) : -1);

  const point = (s: typeof app.snapshot.raw) => ({ x: (left ? s.lx : s.rx) / FULL, y: (left ? s.ly : s.ry) / FULL });
  const raw = $derived(point(app.snapshot.raw));
  const out = $derived(point(app.snapshot.out));
  /** Kenar turunda ölçülen şekil bulunan merkeze göre çizilir. */
  const partial = $derived(
    run?.step === "range"
      ? { center_x: run.center[0], center_y: run.center[1], inner: 0, outer: 1, range: null }
      : undefined,
  );

  const percent = (v: number) => `${(v * 100).toFixed(1)}%`;
  const rows = $derived(
    report
      ? [
          [tr("centerOffset"), percent(report.offset), percent(0)],
          [tr("circleError"), percent(report.errorBefore), percent(report.errorAfter)],
          [tr("rangeRow"), `${percent(report.edgeMin)} – ${percent(report.edgeMax)}`, percent(1)],
        ]
      : [],
  );

  async function saveThen(next: boolean) {
    await saveCalibration();
    if (next) openWizard(1);
    else await closeWizard();
  }
</script>

<div class="wizard">
  <header>
    <div>
      <h1>{tr(left ? "leftStick" : "rightStick")}</h1>
      <p class="muted">{tr("introText")}</p>
    </div>
    <button class="btn small" onclick={closeWizard}>{tr("cancel")}</button>
  </header>

  <div class="columns">
    <div class="stage">
      <Scope {raw} out={report ? out : undefined} cal={report?.cal ?? partial} edges={run?.step === "range" ? run.edges : report ? undefined : emptyEdges()} />
      {#if at === 0}
        <svg class="over" viewBox="-1.2 -1.2 2.4 2.4" aria-hidden="true">
          <circle class="count" r="1.1" pathLength="1" stroke-dasharray="{run?.progress ?? 0} 1" />
        </svg>
      {:else if at === 1}
        <svg class="over" viewBox="-1.2 -1.2 2.4 2.4" aria-hidden="true">
          {#each arrows as angle, i (angle)}
            <path class={["arrow", { done: run?.released[i] }]} transform="rotate({angle})" d="M.78 -.09L.9 0L.78 .09" />
          {/each}
        </svg>
      {/if}
    </div>

    <div class="guide">
      {#if report}
        <h2>{tr("resultTitle")}</h2>
        <p>{tr(verdict[health(report)])}</p>
        <table class="num">
          <thead><tr><td></td><th>{tr("before")}</th><th>{tr("after")}</th></tr></thead>
          <tbody>
            {#each rows as [name, was, now] (name)}
              <tr><td>{name}</td><td>{was}</td><td class="now">{now}</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="muted num">
          {tr("jitter")} {percent(report.noise)} · {tr("returnSpread")} {percent(report.spread)} · {tr("innerZone")} {percent(report.cal.inner)}
        </p>
        <p class="muted">{tr("resultTry")}</p>
        <div class="actions">
          {#if left}
            <button class="btn primary" onclick={() => saveThen(true)}>{tr("saveNext")}</button>
            <button class="btn" onclick={() => saveThen(false)}>{tr("save")}</button>
          {:else}
            <button class="btn primary" onclick={() => saveThen(false)}>{tr("save")}</button>
          {/if}
          <button class="btn" onclick={() => calibrate(wizard.stick)}>{tr("again")}</button>
        </div>
      {:else}
        <ol>
          {#each steps as step, i (step.id)}
            <li class={{ now: i === at, done: i < at, wait: at >= 0 && i > at }} aria-current={i === at ? "step" : undefined}>
              <span class="mark">{#if i < at}<Icon name="check" size={15} />{:else}{i + 1}{/if}</span>
              <div>
                <h2>{tr(step.title)}</h2>
                <p>{tr(step.text)}</p>
                <p class="muted">{tr(step.why)}</p>
                {#if i === at}
                  <progress value={run?.progress ?? 0}></progress>
                  {#if i === 0 && run?.moved}<p class="warning">{tr("restMoved")}</p>{/if}
                {/if}
              </div>
            </li>
          {/each}
        </ol>
        {#if at < 0}
          {#if wizard.stopped}<p class="warning">{tr("stopped")}</p>{/if}
          <button class="btn primary" disabled={app.snapshot.selected === null} onclick={() => calibrate(wizard.stick)}>
            {tr("begin")}
          </button>
        {/if}
      {/if}
    </div>
  </div>
</div>

<style>
  .wizard {
    display: flex;
    flex-direction: column;
    gap: 24px;
    max-width: 1040px;
  }
  header {
    display: flex;
    justify-content: space-between;
    align-items: flex-start;
  }
  .columns {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
    gap: 40px;
    align-items: start;
  }
  .stage {
    position: relative;
    aspect-ratio: 1;
    width: 100%;
    max-width: 460px;
    justify-self: center;
  }
  .over {
    position: absolute;
    inset: 0;
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .count {
    stroke: var(--accent);
    stroke-width: 0.045;
    rotate: -90deg;
  }
  .arrow {
    stroke: var(--soft);
    stroke-width: 0.028;
  }
  .arrow.done {
    stroke: var(--ok);
  }
  .guide {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    gap: 16px;
  }
  ol {
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  li {
    display: flex;
    gap: 14px;
  }
  li.done,
  li.wait {
    opacity: 0.45;
  }
  li div {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .mark {
    flex: none;
    width: 26px;
    height: 26px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    border: 1px solid var(--border-strong);
    font-size: 13px;
    font-weight: 600;
  }
  .now .mark {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  :global([data-theme="light"]) .now .mark {
    color: #fff;
  }
  .done .mark {
    color: var(--ok);
  }
  progress {
    appearance: none;
    width: 100%;
    height: 6px;
    margin-top: 8px;
  }
  progress::-webkit-progress-bar {
    background: var(--raise);
    border-radius: 3px;
  }
  progress::-webkit-progress-value {
    background: var(--accent);
    border-radius: 3px;
  }
  .warning {
    color: var(--warn);
    font-size: 13px;
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--muted);
  }
  th,
  td + td {
    text-align: right;
  }
  tbody td {
    padding: 9px 0;
    border-top: 1px solid var(--border);
  }
  td.now {
    font-weight: 600;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 10px;
  }
</style>
