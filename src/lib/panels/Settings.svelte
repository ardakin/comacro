<script lang="ts">
  import { onDestroy } from "svelte";
  import { captureHotkey } from "../api";
  import { app, guard, notify, tr, updateSettings } from "../app.svelte";
  import { blocksTyping, keyLabel, shortcut } from "../keys";
  import type { Lang } from "../i18n";
  import type { PadKind, Theme } from "../types";

  type Field = "record" | "play" | "stop";
  /** Tuş beklenen satır; `keys` basılı tutulan birleşim. */
  let capture = $state<{ field: Field; keys: string | null; code: string } | null>(null);
  const busy = $derived(app.snapshot.mode === "recording" || app.snapshot.mode === "playing");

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

  async function begin(field: Field) {
    if (capture?.field === field) return end();
    capture = { field, keys: null, code: "" };
    await guard(() => captureHotkey(true));
  }

  async function end() {
    if (!capture) return;
    capture = null;
    await guard(() => captureHotkey(false));
  }

  function onkeydown(e: KeyboardEvent) {
    if (!capture) return;
    e.preventDefault();
    if (!e.repeat) capture = { ...capture, keys: shortcut(e), code: e.code };
  }

  // Tuş bırakılınca kaydedilir: basılıyken kaydedilse yeni kısayol o anda tetiklenirdi.
  async function onkeyup(e: KeyboardEvent) {
    if (!capture?.keys || e.code !== capture.code) return;
    e.preventDefault();
    const { field, keys } = capture;
    // Durdurma tuşu yalnız kayıt ve oynatmada yakalandığı için düz harf olabilir.
    if (field !== "stop" && blocksTyping(keys)) {
      notify(tr("needsModifier", { key: keyLabel(keys) }));
      capture = { field, keys: null, code: "" };
      return;
    }
    capture = null;
    await updateSettings({ hotkeys: { ...$state.snapshot(app.settings.hotkeys), [field]: keys } });
    await guard(() => captureHotkey(false));
  }

  onDestroy(end);
</script>

<svelte:window {onkeydown} {onkeyup} onblur={end} />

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
      {const on = $derived(capture?.field === field)}
      <div class="row">
        <span id="hotkey-{field}">{tr(label)}</span>
        <button class={["key", { on }]} aria-labelledby="hotkey-{field}" disabled={busy} onclick={() => begin(field)}>
          {on ? (capture?.keys ? keyLabel(capture.keys) : tr("pressKey")) : keyLabel(app.settings.hotkeys[field])}
        </button>
      </div>
    {/each}
    <p class="muted">{tr("hotkeyHint")} {tr("stopNote")}</p>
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
  label,
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
  }
  label select,
  .key {
    width: 180px;
  }
  .key {
    height: 36px;
    border-radius: 8px;
    border: 1px solid var(--border-strong);
    font-weight: 500;
  }
  .key:hover:not(:disabled) {
    background: var(--raise);
  }
  .key.on {
    border-color: var(--accent);
    background: color-mix(in srgb, var(--accent) 14%, transparent);
    color: var(--accent);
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
