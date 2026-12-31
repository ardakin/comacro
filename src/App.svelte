<script lang="ts">
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { onMount } from "svelte";
  import { app, start, tr, guard } from "./lib/app.svelte";
  import Icon from "./lib/Icon.svelte";
  import Logo from "./lib/Logo.svelte";
  import Sidebar from "./lib/panels/Sidebar.svelte";
  import Studio from "./lib/panels/Studio.svelte";
  import Tester from "./lib/panels/Tester.svelte";
  import Drift from "./lib/panels/Drift.svelte";
  import Settings from "./lib/panels/Settings.svelte";

  const pages = [
    ["studio", "studio"],
    ["drift", "tabDrift"],
    ["test", "tabTest"],
    ["settings", "tabSettings"],
  ] as const;
  let page = $state<(typeof pages)[number][0]>("studio");

  onMount(start);

  $effect(() => {
    document.documentElement.dataset.theme = app.settings.theme;
    document.documentElement.lang = app.settings.lang;
  });
</script>

<div class="window">
  <div class="brand" data-tauri-drag-region>
    <Logo />
    <span>comacro</span>
  </div>
  <header data-tauri-drag-region>
    <nav data-tauri-drag-region>
      {#each pages as [id, label] (id)}
        <button class={{ on: page === id }} onclick={() => (page = id)}>{tr(label)}</button>
      {/each}
    </nav>
    <div class="controls">
      <button aria-label={tr("minimize")} onclick={() => guard(() => getCurrentWindow().minimize())}>
        <Icon name="minimize" />
      </button>
      <button aria-label={tr("maximize")} onclick={() => guard(() => getCurrentWindow().toggleMaximize())}>
        <Icon name="maximize" />
      </button>
      <button class="quit" aria-label={tr("close")} onclick={() => guard(() => getCurrentWindow().close())}>
        <Icon name="close" />
      </button>
    </div>
  </header>
  <Sidebar onPick={() => (page = "studio")} />
  <main>
    {#if page === "studio"}
      <Studio />
    {:else if page === "drift"}
      <Drift />
    {:else if page === "test"}
      <Tester />
    {:else}
      <Settings />
    {/if}
  </main>
</div>

<div class="toasts" aria-live="polite">
  {#each app.notices as notice (notice)}
    <div class="toast">
      <span>{notice}</span>
      <button aria-label={tr("close")} onclick={() => (app.notices = app.notices.filter((n) => n !== notice))}>
        <Icon name="close" size={14} />
      </button>
    </div>
  {/each}
</div>

<style>
  .window {
    display: grid;
    grid-template-columns: 260px minmax(0, 1fr);
    grid-template-rows: 56px minmax(0, 1fr);
    height: 100vh;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 11px;
    padding: 4px 22px 0;
    background: var(--side);
    border-right: 1px solid var(--border);
    font-weight: 600;
    font-size: 17px;
    letter-spacing: -0.035em;
  }
  .brand > * {
    pointer-events: none;
  }
  header {
    display: flex;
    justify-content: space-between;
    padding-left: 32px;
  }
  nav {
    display: flex;
    flex: 1;
    gap: 26px;
  }
  nav button {
    color: var(--muted);
    font-weight: 500;
    border-block: 1.5px solid transparent;
  }
  nav button:hover {
    color: var(--text);
  }
  nav button.on {
    color: var(--text);
    border-bottom-color: var(--text);
  }
  .controls {
    display: flex;
    align-self: flex-start;
  }
  .controls button {
    width: 46px;
    height: 36px;
    display: grid;
    place-items: center;
    color: var(--muted);
  }
  .controls button:hover {
    background: var(--raise);
    color: var(--text);
  }
  .controls .quit:hover {
    background: #c42b1c;
    color: #fff;
  }
  main {
    min-width: 0;
    min-height: 0;
    overflow: auto;
    padding: 22px 32px 24px;
  }
  .toasts {
    position: fixed;
    right: 16px;
    bottom: 16px;
    display: flex;
    flex-direction: column;
    gap: 8px;
    max-width: 380px;
  }
  .toast {
    display: flex;
    gap: 12px;
    align-items: start;
    padding: 12px 14px;
    border-radius: 12px;
    background: var(--raise);
    border: 1px solid var(--warn);
  }
</style>
