import { defineConfig } from "vitest/config";
import { svelte } from "@sveltejs/vite-plugin-svelte";

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  // Vitest CSS dosyalarını varsayılan olarak boşaltır; logo testi temaları okuyor.
  test: { css: { include: [/app\.css/] } },
});
