<script lang="ts">
  import { app, tr, updateSettings } from "../app.svelte";
  import type { Lang } from "../i18n";
  import type { PadKind, Theme } from "../types";

  let keys = $state({ ...app.settings.hotkeys });
  let saved = $state(false);

  const fields = [
    ["record", "hotkeyRecord"],
    ["play", "hotkeyPlay"],
    ["stop", "hotkeyStop"],
  ] as const;

  /** Önizleme renkleri app.css'teki temalarla aynı. */
  const themes: { id: Theme; label: "dark" | "themeMidnight" | "light"; bg: string; card: string; accent: string }[] = [
    { id: "dark", label: "dark", bg: "#0a0a0c", card: "#19191f", accent: "#8b7cff" },
    { id: "midnight", label: "themeMidnight", bg: "#090e1a", card: "#172136", accent: "#4ea1ff" },
    { id: "light", label: "light", bg: "#fafafb", card: "#e9e9ee", accent: "#5a46e0" },
  ];

  async function apply() {
    saved = await updateSettings({ hotkeys: { ...keys } });
    if (!saved) keys = { ...app.settings.hotkeys };
  }
</script>

<div class="settings">
  <h1>{tr("tabSettings")}</h1>

  <section class="card">
    <h2>{tr("theme")}</h2>
    <div class="themes">
      {#each themes as t (t.id)}
        <button class={{ on: app.settings.theme === t.id }} onclick={() => updateSettings({ theme: t.id })}>
          <span class="preview" style:background={t.bg}>
            <i style:background={t.card}></i><i style:background={t.accent}></i>
          </span>
          {tr(t.label)}
        </button>
      {/each}
    </div>
  </section>

  <section class="card">
    <h2>{tr("appearance")}</h2>
    <label>
      {tr("language")}
      <select value={app.settings.lang} onchange={(e) => updateSettings({ lang: e.currentTarget.value as Lang })}>
        <option value="tr">Türkçe</option>
        <option value="en">English</option>
      </select>
    </label>
    <label>
      {tr("look")}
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
  </section>

  <section class="card">
    <h2>{tr("hotkeys")}</h2>
    {#each fields as [field, label] (field)}
      <label>
        {tr(label)}
        <input type="text" bind:value={keys[field]} oninput={() => (saved = false)} />
      </label>
    {/each}
    <p class="muted">{tr("stopNote")}</p>
    <button class="btn small" onclick={apply}>{saved ? tr("saved") : tr("apply")}</button>
  </section>

  <p class="muted">{tr("offline")}</p>
</div>

<style>
  .settings {
    display: flex;
    flex-direction: column;
    gap: 16px;
    max-width: 640px;
  }
  section {
    display: flex;
    flex-direction: column;
    gap: 12px;
  }
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  label input,
  label select {
    width: 180px;
  }
  .themes {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 12px;
  }
  .themes button {
    display: flex;
    flex-direction: column;
    gap: 8px;
    align-items: stretch;
    padding: 8px;
    border-radius: 12px;
    border: 1.5px solid var(--border);
  }
  .themes button.on {
    border-color: var(--accent);
  }
  .preview {
    display: flex;
    gap: 6px;
    align-items: flex-end;
    height: 56px;
    padding: 8px;
    border-radius: 8px;
  }
  .preview i {
    height: 14px;
    border-radius: 4px;
    flex: 1;
  }
</style>
