<script lang="ts">
  const PATHS = {
    minimize: '<path d="M6 12h12"/>',
    maximize: '<rect x="6.5" y="6.5" width="11" height="11" rx="2"/>',
    close: '<path d="M7 7l10 10M17 7L7 17"/>',
    plus: '<path d="M12 5v14M5 12h14"/>',
    play: '<path d="M8 5.5v13l11-6.5z" fill="currentColor"/>',
    stop: '<rect x="7" y="7" width="10" height="10" rx="2" fill="currentColor"/>',
    more: '<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>',
    loop: '<path d="M17 3l3 3-3 3"/><path d="M4 11V9a3 3 0 013-3h13M7 21l-3-3 3-3"/><path d="M20 13v2a3 3 0 01-3 3H4"/>',
    check: '<path d="M5.5 12.5l4.2 4.2L18.5 8"/>',
    speed: '<path d="M5 18a9 9 0 1114 0"/><path d="M12 13l4-4"/>',
  };
  let { name, size = 17 }: { name: keyof typeof PATHS; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <!-- eslint-disable-next-line svelte/no-at-html-tags: sabit içerik -->
  {@html PATHS[name]}
</svg>

<style>
  svg {
    flex: none;
  }
</style>
