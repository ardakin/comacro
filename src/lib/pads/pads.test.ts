import { describe, expect, test } from "vitest";
import { PART_IDS } from "./ids";
import { partView } from "./view";
import { NEUTRAL } from "../types";

const files = import.meta.glob<string>("./*.svg", { query: "?raw", import: "default", eager: true });
const svg = (kind: string) => files[`./${kind}.svg`];

describe.each(["xbox", "ps4", "ps5", "generic"])("%s.svg", (kind) => {
  test.each(PART_IDS)("%s bir kez geçer", (id) => {
    expect(svg(kind).split(`id="${id}"`).length - 1).toBe(1);
  });
  test("betik ve dış bağlantı içermez", () => {
    expect(svg(kind)).not.toMatch(/<script|<foreignObject|\son\w+=|href=/i);
  });
});

describe("partView", () => {
  test("boş durumda hiçbir parça yanmaz", () => {
    for (const id of PART_IDS) expect(partView(NEUTRAL, id)).toEqual({ level: 0, dx: 0, dy: 0 });
  });
  test.each([
    ["btn-south", 0x1000], ["btn-east", 0x2000], ["btn-west", 0x4000], ["btn-north", 0x8000],
    ["btn-lb", 0x0100], ["btn-rb", 0x0200], ["btn-back", 0x0020], ["btn-start", 0x0010], ["btn-guide", 0x0400],
    ["dpad-up", 0x0001], ["dpad-down", 0x0002], ["dpad-left", 0x0004], ["dpad-right", 0x0008],
    ["stick-l", 0x0040], ["stick-r", 0x0080],
  ] as const)("%s yalnızca kendi bitiyle yanar", (id, buttons) => {
    const lit = PART_IDS.filter((p) => partView({ ...NEUTRAL, buttons }, p).level === 1);
    expect(lit).toEqual([id]);
  });
  test("tetik basıncı orantılıdır", () => {
    expect(partView({ ...NEUTRAL, lt: 51 }, "trig-l").level).toBeCloseTo(0.2);
    expect(partView({ ...NEUTRAL, rt: 255 }, "trig-r").level).toBe(1);
  });
  test("yukarı itilen stick ekranda yukarı gider", () => {
    const v = partView({ ...NEUTRAL, lx: 32767, ly: 32767 }, "stick-l");
    expect([v.dx, v.dy]).toEqual([1, -1]);
  });
});
