<script lang="ts">
  import { app, tr, guard } from "../app.svelte";
  import { send } from "../api";
</script>

{#if !app.snapshot.driverOk}
  <div class="notice">
    <div>
      <strong>{tr("driverMissing")}</strong>
      <p class="muted">{tr("driverGet")}</p>
    </div>
    <button onclick={() => guard(() => send({ type: "checkDriver" }))}>{tr("retry")}</button>
  </div>
{/if}

<style>
  .notice {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    padding: 10px 12px;
    border-radius: 10px;
    border: 1px solid var(--warn);
  }
  p {
    user-select: text;
  }
</style>
