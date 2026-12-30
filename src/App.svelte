<script lang="ts">
  import { onMount } from "svelte";
  import { app, start, tr, updateSettings, guard } from "./lib/app.svelte";
  import { send } from "./lib/api";
  import Pad from "./lib/pads/Pad.svelte";
  import Profiles from "./lib/panels/Profiles.svelte";
  import Transport from "./lib/panels/Transport.svelte";
  import Timeline from "./lib/panels/Timeline.svelte";
  import Drift from "./lib/panels/Drift.svelte";
  import Settings from "./lib/panels/Settings.svelte";
  import DriverNotice from "./lib/panels/DriverNotice.svelte";
  import { padKind } from "./lib/app.svelte";
  import type { PadKind } from "./lib/types";

  const tabs = ["tabMacro", "tabDrift", "tabSettings"] as const;
  let tab = $state<(typeof tabs)[number]>("tabMacro");

  const modeKey = {
    idle: "modeIdle",
    correction: "modeCorrection",
    recording: "modeRecording",
    playing: "modePlaying",
  } as const;

  onMount(start);

  $effect(() => {
    document.documentElement.dataset.theme = app.settings.theme;
    document.documentElement.lang = app.settings.lang;
  });
</script>

<div class="layout">
  <Profiles />

  <main class="stage">
    <header>
      <div class="device">
        <span class={["dot", { on: app.snapshot.pads.length > 0 }]}></span>
        {#if app.snapshot.pads.length}
          <select
            value={app.snapshot.selected}
            onchange={(e) => guard(() => send({ type: "select", id: Number(e.currentTarget.value) }))}
          >
            {#each app.snapshot.pads as p (p.id)}
              <option value={p.id}>{p.name}</option>
            {/each}
          </select>
        {:else}
          <span class="muted">{tr("noPad")}</span>
        {/if}
      </div>
      <label class="look">
        <span class="muted">{tr("look")}</span>
        <select
          value={app.settings.kindOverride ?? ""}
          onchange={(e) => updateSettings({ kindOverride: (e.currentTarget.value || null) as PadKind | null })}
        >
          <option value="">{tr("auto")}</option>
          <option value="xbox">Xbox</option>
          <option value="ps5">PS5</option>
          <option value="ps4">PS4</option>
          <option value="generic">{tr("generic")}</option>
        </select>
      </label>
      <span class="mode {app.snapshot.mode}">{tr(modeKey[app.snapshot.mode])}</span>
    </header>

    <DriverNotice />

    <div class="art">
      <Pad kind={padKind()} state={app.snapshot.out} raw={tab === "tabDrift" ? app.snapshot.raw : undefined} />
    </div>

    <Transport />
    <Timeline />
  </main>

  <aside class="panel side">
    <nav>
      {#each tabs as name (name)}
        <button class={{ selected: tab === name }} onclick={() => (tab = name)}>{tr(name)}</button>
      {/each}
    </nav>
    {#if tab === "tabMacro"}
      <p class="muted">{tr("offline")}</p>
      <dl>
        <dt>{app.settings.hotkeys.record}</dt>
        <dd>{tr("record")}</dd>
        <dt>{app.settings.hotkeys.play}</dt>
        <dd>{tr("play")}</dd>
        <dt>{app.settings.hotkeys.stop}</dt>
        <dd>{tr("hotkeyStop")}</dd>
      </dl>
    {:else if tab === "tabDrift"}
      <Drift />
    {:else}
      <Settings />
    {/if}
  </aside>
</div>

<div class="toasts" aria-live="polite">
  {#each app.notices as notice (notice)}
    <div class="toast">
      <span>{notice}</span>
      <button aria-label={tr("close")} onclick={() => (app.notices = app.notices.filter((n) => n !== notice))}>✕</button>
    </div>
  {/each}
</div>

<style>
  .layout {
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr) 260px;
    gap: 12px;
    height: 100vh;
    padding: 12px;
  }
  .stage {
    display: flex;
    flex-direction: column;
    gap: 10px;
    min-height: 0;
  }
  header {
    display: flex;
    align-items: center;
    gap: 14px;
  }
  .device {
    display: flex;
    align-items: center;
    gap: 8px;
    flex: 1;
    min-width: 0;
  }
  .device select {
    min-width: 0;
    max-width: 100%;
  }
  .look {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .dot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--muted);
    flex: none;
  }
  .dot.on {
    background: #34d399;
  }
  .mode {
    padding: 4px 12px;
    border-radius: 999px;
    background: var(--control);
    white-space: nowrap;
  }
  .mode.recording {
    background: var(--danger);
    color: #fff;
  }
  .mode.playing,
  .mode.correction {
    background: var(--accent);
    color: var(--on-accent);
  }
  .art {
    flex: 1;
    min-height: 0;
  }
  .side {
    display: flex;
    flex-direction: column;
    gap: 12px;
    overflow-y: auto;
  }
  nav {
    display: flex;
    gap: 4px;
  }
  nav button {
    flex: 1;
    padding-inline: 4px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 6px 10px;
    margin: 0;
  }
  dt {
    font-weight: 600;
  }
  dd {
    margin: 0;
    color: var(--muted);
  }
  .toasts {
    position: fixed;
    right: 12px;
    bottom: 12px;
    display: flex;
    flex-direction: column;
    gap: 6px;
    max-width: 360px;
  }
  .toast {
    display: flex;
    gap: 10px;
    align-items: start;
    padding: 10px 12px;
    border-radius: 10px;
    background: var(--panel);
    border: 1px solid var(--warn);
  }
</style>
