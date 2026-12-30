import type { PadState } from "../types";
import type { PartId } from "./ids";

/** `level`: 0..1 yanma miktarı. `dx`/`dy`: -1..1 stick kayması, ekran yönünde (+y aşağı). */
export interface PartView {
  level: number;
  dx: number;
  dy: number;
}

const BIT: Partial<Record<PartId, number>> = {
  "dpad-up": 0x0001,
  "dpad-down": 0x0002,
  "dpad-left": 0x0004,
  "dpad-right": 0x0008,
  "btn-start": 0x0010,
  "btn-back": 0x0020,
  "stick-l": 0x0040,
  "stick-r": 0x0080,
  "btn-lb": 0x0100,
  "btn-rb": 0x0200,
  "btn-guide": 0x0400,
  "btn-south": 0x1000,
  "btn-east": 0x2000,
  "btn-west": 0x4000,
  "btn-north": 0x8000,
};

export function partView(s: PadState, id: PartId): PartView {
  if (id === "trig-l") return { level: s.lt / 255, dx: 0, dy: 0 };
  if (id === "trig-r") return { level: s.rt / 255, dx: 0, dy: 0 };
  const level = s.buttons & BIT[id]! ? 1 : 0;
  // `0 - y`: -0 üretmemek için.
  if (id === "stick-l") return { level, dx: s.lx / 32767, dy: (0 - s.ly) / 32767 };
  if (id === "stick-r") return { level, dx: s.rx / 32767, dy: (0 - s.ry) / 32767 };
  return { level, dx: 0, dy: 0 };
}
