<script lang="ts">
  import {
    app, tr, select, importFile, exportCurrent, duplicateCurrent, renameCurrent, deleteProfile,
  } from "../app.svelte";

  let renaming = $state(false);
  let draft = $state("");

  const time = (ms: number) => `${(ms / 1000).toFixed(1)} s`;

  async function commit() {
    if (!renaming) return;
    renaming = false;
    await renameCurrent(draft);
  }
</script>

<aside class="panel">
  <h2>{tr("profiles")}</h2>
  <ul>
    {#each app.profiles as p (p.name)}
      <li class={{ selected: app.current?.name === p.name }}>
        {#if renaming && app.current?.name === p.name}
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
          <button class="item" disabled={p.broken} onclick={() => select(p.name)}>
            <span class="name">{p.name}</span>
            <span class="muted">{p.broken ? tr("broken") : time(p.durationMs)}</span>
          </button>
          <button class="remove" title={tr("delete")} aria-label={tr("delete")} onclick={() => deleteProfile(p.name)}>✕</button>
        {/if}
      </li>
    {:else}
      <li class="muted">{tr("noProfiles")}</li>
    {/each}
  </ul>
  <div class="actions">
    <button onclick={importFile}>{tr("import")}</button>
    <button disabled={!app.current} onclick={exportCurrent}>{tr("export")}</button>
    <button
      disabled={!app.current}
      onclick={() => {
        draft = app.current!.name;
        renaming = true;
      }}>{tr("rename")}</button
    >
    <button disabled={!app.current} onclick={duplicateCurrent}>{tr("duplicate")}</button>
  </div>
</aside>

<style>
  aside {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    flex: 1;
    overflow-y: auto;
    min-height: 0;
  }
  li {
    display: flex;
    align-items: center;
    border-radius: 8px;
    margin-bottom: 4px;
  }
  li.selected {
    background: color-mix(in srgb, var(--accent) 18%, transparent);
  }
  .item {
    flex: 1;
    min-width: 0;
    display: flex;
    justify-content: space-between;
    gap: 8px;
    background: none;
    border-color: transparent;
    text-align: left;
  }
  .name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .remove {
    background: none;
    border-color: transparent;
    padding: 4px 8px;
    color: var(--muted);
  }
  input {
    width: 100%;
  }
  .actions {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px;
  }
  .actions button {
    padding-inline: 4px;
    font-size: 12px;
  }
</style>
