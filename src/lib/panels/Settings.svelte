<script lang="ts">
  import { app, tr, updateSettings } from "../app.svelte";
  import type { Lang } from "../i18n";

  let keys = $state({ ...app.settings.hotkeys });
  let saved = $state(false);

  const fields = [
    ["record", "hotkeyRecord"],
    ["play", "hotkeyPlay"],
    ["stop", "hotkeyStop"],
  ] as const;

  async function apply() {
    saved = await updateSettings({ hotkeys: { ...keys } });
    if (!saved) keys = { ...app.settings.hotkeys };
  }
</script>

<label>
  {tr("language")}
  <select value={app.settings.lang} onchange={(e) => updateSettings({ lang: e.currentTarget.value as Lang })}>
    <option value="tr">Türkçe</option>
    <option value="en">English</option>
  </select>
</label>
<label>
  {tr("theme")}
  <select
    value={app.settings.theme}
    onchange={(e) => updateSettings({ theme: e.currentTarget.value as "dark" | "light" })}
  >
    <option value="dark">{tr("dark")}</option>
    <option value="light">{tr("light")}</option>
  </select>
</label>

<h2>{tr("hotkeys")}</h2>
{#each fields as [field, label] (field)}
  <label>
    {tr(label)}
    <input type="text" bind:value={keys[field]} oninput={() => (saved = false)} />
  </label>
{/each}
<button onclick={apply}>{saved ? tr("saved") : tr("apply")}</button>
<p class="muted">{tr("stopNote")}</p>

<style>
  label {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  input {
    width: 120px;
  }
</style>
