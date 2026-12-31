<script lang="ts">
  import { app, tr, select, importFile, pad, guard } from "../app.svelte";
  import { send } from "../api";
  import Icon from "../Icon.svelte";

  let { onPick }: { onPick: () => void } = $props();

  const time = (ms: number) => `${(ms / 1000).toFixed(1)} s`;
</script>

<aside>
  <div class="head">
    <span class="label">{tr("profiles")}</span>
    <button title={tr("import")} aria-label={tr("import")} onclick={importFile}><Icon name="plus" /></button>
  </div>
  <ul>
    {#each app.profiles as p (p.name)}
      <li>
        <button
          class={["item", { on: app.current?.name === p.name }]}
          disabled={p.broken}
          onclick={() => {
            onPick();
            void select(p.name);
          }}
        >
          <b>{p.name}</b>
          <small>{p.broken ? tr("broken") : time(p.durationMs)}</small>
        </button>
      </li>
    {:else}
      <li class="muted empty">{tr("noProfiles")}</li>
    {/each}
  </ul>
  <div class="device">
    <span class={["dot", { on: !!pad() }]}></span>
    {#if app.snapshot.pads.length > 1}
      <select
        value={app.snapshot.selected}
        onchange={(e) => guard(() => send({ type: "select", id: Number(e.currentTarget.value) }))}
      >
        {#each app.snapshot.pads as p (p.id)}
          <option value={p.id}>{p.name}</option>
        {/each}
      </select>
    {:else}
      <div>
        <b>{pad()?.name ?? tr("noPad")}</b>
        {#if pad()}<small>{tr("connected")}</small>{/if}
      </div>
    {/if}
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    min-height: 0;
    padding: 20px 12px 16px;
    background: var(--side);
    border-right: 1px solid var(--border);
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
    padding: 0 10px 12px;
  }
  .head button {
    display: grid;
    color: var(--soft);
  }
  ul {
    list-style: none;
    flex: 1;
    min-height: 0;
    overflow-y: auto;
  }
  .empty {
    padding: 0 10px;
  }
  .item {
    width: 100%;
    display: block;
    text-align: left;
    padding: 10px 12px;
    margin-bottom: 2px;
    border-radius: 10px;
    border: 1px solid transparent;
  }
  .item:hover:not(:disabled) {
    background: var(--card);
  }
  .item.on {
    background: var(--raise);
    border-color: var(--border);
  }
  b {
    display: block;
    font-weight: 500;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  small {
    display: block;
    color: var(--muted);
    font-size: 12px;
    font-variant-numeric: tabular-nums;
  }
  .device {
    display: flex;
    align-items: center;
    gap: 12px;
    border-top: 1px solid var(--border);
    padding: 16px 10px 0;
    min-width: 0;
  }
  .device div {
    min-width: 0;
  }
  .device b {
    font-size: 13px;
  }
  select {
    flex: 1;
    min-width: 0;
  }
  .dot {
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 50%;
    background: var(--muted);
  }
  .dot.on {
    background: var(--ok);
    box-shadow: 0 0 0 4px color-mix(in srgb, var(--ok) 18%, transparent);
  }
</style>
