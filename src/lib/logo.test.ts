import { describe, expect, it } from "vitest";
import css from "../app.css?raw";
import logo from "./Logo.svelte?raw";
import shell from "../App.svelte?raw";

describe("logo follows the theme", () => {
  it("every theme sets its own logo colors", () => {
    const blocks = css.match(/^:root[^{]*\{[^}]*\}/gm)!;
    expect(blocks).toHaveLength(3);
    const pairs = blocks.map((b) => b.match(/--logo-(from|to): #[0-9a-f]{6};/g)?.join(" "));
    expect(pairs.every((p) => p?.includes("--logo-from") && p.includes("--logo-to"))).toBe(true);
    expect(new Set(pairs).size).toBe(3);
  });

  it("the title bar logo is inline SVG painted with those colors", () => {
    expect(logo).toContain("var(--logo-from)");
    expect(logo).toContain("var(--logo-to)");
    expect(shell).toContain("<Logo");
  });
});
