import { describe, expect, it } from "vitest";
import conf from "../../src-tauri/tauri.conf.json";

describe("content security policy", () => {
  // Vite küçük SVG'leri data: adresine gömer; engellenirse logo yayın sürümünde kırılır.
  it("allows inlined images", () => {
    expect(conf.app.security.csp).toMatch(/img-src [^;]*data:/);
  });
});
