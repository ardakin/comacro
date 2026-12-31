import { describe, expect, test } from "vitest";
import { inputInfo, lanes, presses, pushFrame } from "./history";
import { NEUTRAL, type Frame, type PadState } from "./types";

const at = (t_ms: number, patch: Partial<PadState> = {}): Frame => ({ t_ms, state: { ...NEUTRAL, ...patch } });

describe("lanes", () => {
  test("yalnız kullanılan girdiler, sabit sırayla ve basılı aralıklarıyla", () => {
    const frames = [at(0, { buttons: 0x2000 }), at(100, { buttons: 0x3000 }), at(200), at(300, { rt: 255 })];
    expect(lanes(frames, 500)).toEqual([
      { id: "a", spans: [{ start: 100, end: 200 }] },
      { id: "b", spans: [{ start: 0, end: 200 }] },
      { id: "rt", spans: [{ start: 300, end: 500 }] },
    ]);
  });
  test("stick yalnız belirgin itilince sayılır", () => {
    expect(lanes([at(0, { lx: 3000 })], 100)).toEqual([]);
    expect(lanes([at(0, { ry: -20000 })], 100).map((l) => l.id)).toEqual(["rstick"]);
  });
});

test("presses basılma sırasını verir, basılı tutmayı tekrar saymaz", () => {
  const frames = [at(0, { buttons: 0x1000 }), at(10, { buttons: 0x1000, lt: 200 }), at(20), at(30, { buttons: 0x1000 })];
  expect(presses(frames)).toEqual(["a", "lt", "a"]);
});

test("pushFrame yalnız durum değişince ekler", () => {
  const frames: Frame[] = [];
  pushFrame(frames, 0, NEUTRAL);
  pushFrame(frames, 16, { ...NEUTRAL });
  pushFrame(frames, 32, { ...NEUTRAL, lt: 1 });
  expect(frames.map((f) => f.t_ms)).toEqual([0, 32]);
});

test("her girdinin rengi ayrı ve etiket kumanda türüne uyar", () => {
  const faces = ["a", "b", "x", "y"] as const;
  for (const kind of ["xbox", "ps5"] as const) {
    expect(new Set(faces.map((id) => inputInfo(id, kind).color)).size).toBe(4);
  }
  expect(inputInfo("a", "xbox").label).toBe("A");
  expect(inputInfo("a", "ps5").label).toBe("✕");
  expect(inputInfo("lb", "ps4").label).toBe("L1");
  expect(inputInfo("lb", "generic").label).toBe("LB");
});
