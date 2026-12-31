<script lang="ts">
  import {
    app, tr, padKind, toggleRecord, togglePlay, renameCurrent, duplicateCurrent, exportCurrent, deleteProfile,
  } from "../app.svelte";
  import { presses } from "../history";
  import { keyLabel } from "../keys";
  import Icon from "../Icon.svelte";
  import Pad from "../pads/Pad.svelte";
  import DriverNotice from "./DriverNotice.svelte";
  import History from "./History.svelte";

  let menu = $state(false);
  let renaming = $state(false);
  let draft = $state("");

  const isRecording = $derived(app.snapshot.mode === "recording");
  const playing = $derived(app.snapshot.mode === "playing");

  const subtitle = $derived.by(() => {
    if (isRecording) return tr("recordingNow", { s: (app.snapshot.recordMs / 1000).toFixed(1) });
    const mac = app.current;
    if (!mac) return tr("noMacro");
    const date = new Date(mac.created_at);
    return [
      `${(mac.duration_ms / 1000).toFixed(1)} s`,
      tr("inputs", { n: presses(mac.frames).length }),
      ...(Number.isNaN(date.getTime()) ? [] : [date.toLocaleDateString(app.settings.lang)]),
    ].join(" · ");
  });

  async function commit() {
    if (!renaming) return;
    renaming = false;
    await renameCurrent(draft);
  }
</script>

<svelte:window onclick={() => (menu = false)} />

<div class="studio">
  <div class="head">
    <div class="title">
      {#if renaming}
        <!-- svelte-ignore a11y_autofocus -->
        <input
          type="text"
          autofocus
          bind:value={draft}
          onblur={commit}
          onkeydown={(e) => {
            if (e.key === "Enter") void commit();
            if (e.key === "Escape") renaming = false;
          }}
        />
      {:else}
        <h1>{app.current?.name ?? tr("newMacro")}</h1>
      {/if}
      <p class="muted">{subtitle}</p>
    </div>

    <button
      class={["btn", "record", { live: isRecording }]}
      disabled={playing || app.snapshot.selected === null}
      onclick={toggleRecord}
    >
      {#if isRecording}
        <Icon name="stop" size={15} />{tr("stopRecord")}
      {:else}
        <span class="recdot"></span>{tr("record")} <kbd>{keyLabel(app.settings.hotkeys.record)}</kbd>
      {/if}
    </button>
    <button
      class="btn primary"
      disabled={isRecording || (!playing && (!app.current || !app.snapshot.driverOk))}
      onclick={togglePlay}
    >
      <Icon name={playing ? "stop" : "play"} size={15} />
      {playing ? tr("stop") : tr("play")}
      <kbd>{keyLabel(playing ? app.settings.hotkeys.stop : app.settings.hotkeys.play)}</kbd>
    </button>
    <div class="more">
      <button
        class="btn icon"
        aria-label={tr("more")}
        aria-expanded={menu}
        disabled={!app.current || isRecording}
        onclick={(e) => {
          e.stopPropagation();
          menu = !menu;
        }}
      >
        <Icon name="more" />
      </button>
      {#if menu}
        <div class="menu">
          <button
            onclick={() => {
              draft = app.current!.name;
              renaming = true;
            }}>{tr("rename")}</button
          >
          <button onclick={duplicateCurrent}>{tr("duplicate")}</button>
          <button onclick={exportCurrent}>{tr("export")}</button>
          <button class="danger" onclick={() => deleteProfile(app.current!.name)}>{tr("delete")}</button>
        </div>
      {/if}
    </div>
  </div>

  <DriverNotice />

  <div class="art">
    <Pad kind={padKind()} state={app.snapshot.out} />
  </div>

  <History />

  <div class="foot">
    <label>
      <Icon name="loop" />{tr("repeat")}
      <select bind:value={app.forever}>
        <option value={true}>{tr("forever")}</option>
        <option value={false}>{tr("times")}</option>
      </select>
      {#if !app.forever}
        <input type="number" min="1" max="999" bind:value={app.times} />
      {/if}
    </label>
    <label>
      <Icon name="speed" />{tr("speed")}
      <select bind:value={app.speed}>
        {#each [0.25, 0.5, 0.75, 1, 1.25, 1.5, 2, 3, 4] as s (s)}
          <option value={s}>{s}×</option>
        {/each}
      </select>
    </label>
  </div>
</div>

<style>
  .studio {
    display: flex;
    flex-direction: column;
    gap: 16px;
    height: 100%;
    min-height: 560px;
  }
  .head {
    display: flex;
    align-items: flex-start;
    gap: 10px;
  }
  .title {
    flex: 1;
    min-width: 0;
  }
  h1 {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .title input {
    font-size: 20px;
    width: 100%;
  }
  .recdot {
    width: 9px;
    height: 9px;
    border-radius: 50%;
    background: var(--danger);
  }
  .record.live,
  .record.live:hover:not(:disabled) {
    background: var(--danger);
    border-color: var(--danger);
    color: #fff;
  }
  .primary kbd {
    color: inherit;
    opacity: 0.55;
    border-color: currentColor;
  }
  .icon {
    width: 40px;
    padding: 0;
  }
  .more {
    position: relative;
  }
  .menu {
    position: absolute;
    right: 0;
    top: 46px;
    z-index: 5;
    min-width: 190px;
    padding: 6px;
    background: var(--raise);
    border: 1px solid var(--border-strong);
    border-radius: 12px;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.35);
  }
  .menu button {
    display: block;
    width: 100%;
    text-align: left;
    padding: 7px 10px;
    border-radius: 8px;
  }
  .menu button:hover {
    background: var(--card);
  }
  .menu .danger {
    color: var(--danger);
  }
  .art {
    flex: 1;
    min-height: 200px;
    position: relative;
    background: radial-gradient(50% 58% at 50% 50%, color-mix(in srgb, var(--accent) 10%, transparent), transparent);
  }
  .art :global(.pad) {
    position: absolute;
    inset: 0;
  }
  .foot {
    display: flex;
    gap: 28px;
    color: var(--muted);
    font-size: 13px;
  }
  .foot label {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .foot select {
    color: var(--text);
    padding: 3px 8px;
  }
  .foot input {
    width: 70px;
    padding: 3px 8px;
    color: var(--text);
  }
</style>
