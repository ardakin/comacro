import type { Frame, PadKind, PadState } from "./types";

export const INPUTS = [
  "a", "b", "x", "y", "lb", "rb", "lt", "rt",
  "up", "down", "left", "right", "lstick", "rstick", "ls", "rs", "back", "start", "guide",
] as const;
export type InputId = (typeof INPUTS)[number];

export interface Span {
  start: number;
  end: number;
}
export interface Lane {
  id: InputId;
  spans: Span[];
}

const BIT: Partial<Record<InputId, number>> = {
  up: 0x0001, down: 0x0002, left: 0x0004, right: 0x0008, start: 0x0010, back: 0x0020,
  ls: 0x0040, rs: 0x0080, lb: 0x0100, rb: 0x0200, guide: 0x0400,
  a: 0x1000, b: 0x2000, x: 0x4000, y: 0x8000,
};
/** Küçük oynamalar (drift, parmak dayaması) girdi sayılmaz. */
const STICK_ACTIVE = 0.25 * 32767;
const TRIGGER_ACTIVE = 30;

export function active(s: PadState, id: InputId): boolean {
  if (id === "lt" || id === "rt") return s[id] > TRIGGER_ACTIVE;
  if (id === "lstick") return Math.hypot(s.lx, s.ly) > STICK_ACTIVE;
  if (id === "rstick") return Math.hypot(s.rx, s.ry) > STICK_ACTIVE;
  return (s.buttons & BIT[id]!) !== 0;
}

export function lanes(frames: Frame[], duration: number): Lane[] {
  return INPUTS.flatMap((id) => {
    const spans: Span[] = [];
    let start: number | null = null;
    for (const f of frames) {
      const on = active(f.state, id);
      if (on && start === null) start = f.t_ms;
      else if (!on && start !== null) {
        spans.push({ start, end: f.t_ms });
        start = null;
      }
    }
    if (start !== null) spans.push({ start, end: Math.max(duration, start) });
    return spans.length ? [{ id, spans }] : [];
  });
}

export function presses(frames: Frame[]): InputId[] {
  const out: InputId[] = [];
  let held = new Set<InputId>();
  for (const f of frames) {
    const now = new Set(INPUTS.filter((id) => active(f.state, id)));
    for (const id of now) if (!held.has(id)) out.push(id);
    held = now;
  }
  return out;
}

export function pushFrame(frames: Frame[], t_ms: number, state: PadState): void {
  const last = frames.at(-1)?.state;
  if (last && (Object.keys(state) as (keyof PadState)[]).every((k) => last[k] === state[k])) return;
  frames.push({ t_ms, state: { ...state } });
}

const PLAYSTATION: Partial<Record<InputId, string>> = {
  a: "✕", b: "○", x: "□", y: "△", lb: "L1", rb: "R1", lt: "L2", rt: "R2", ls: "L3", rs: "R3",
  back: "Share", start: "Options", guide: "PS",
};
const LABEL: Record<InputId, string> = {
  a: "A", b: "B", x: "X", y: "Y", lb: "LB", rb: "RB", lt: "LT", rt: "RT",
  up: "↑", down: "↓", left: "←", right: "→", lstick: "L ◎", rstick: "R ◎", ls: "LS", rs: "RS",
  back: "View", start: "Menu", guide: "Guide",
};
const COLOR: Record<InputId, string> = {
  a: "#3ddc84", b: "#ff5d5d", x: "#4ea1ff", y: "#ffd23f", lb: "#b18cff", rb: "#ff9d4d",
  lt: "#2dd4bf", rt: "#f472b6", up: "#a3e635", down: "#38bdf8", left: "#fb7185", right: "#fbbf24",
  lstick: "#818cf8", rstick: "#e879f9", ls: "#94a3b8", rs: "#cbd5e1", back: "#7dd3fc",
  start: "#86efac", guide: "#fda4af",
};
const PLAYSTATION_COLOR: Partial<Record<InputId, string>> = {
  a: "#6ea8ff", b: "#ff6b6b", x: "#ff8ad4", y: "#3ddc97",
};

export function inputInfo(id: InputId, kind: PadKind): { label: string; color: string } {
  const ps = kind === "ps4" || kind === "ps5";
  return {
    label: (ps && PLAYSTATION[id]) || LABEL[id],
    color: (ps && PLAYSTATION_COLOR[id]) || COLOR[id],
  };
}

/** Kumanda çizimindeki parçaların girdi karşılığı. */
export const PART_INPUT: Record<string, InputId> = {
  "btn-south": "a", "btn-east": "b", "btn-west": "x", "btn-north": "y",
  "btn-lb": "lb", "btn-rb": "rb", "btn-back": "back", "btn-start": "start", "btn-guide": "guide",
  "trig-l": "lt", "trig-r": "rt", "stick-l": "lstick", "stick-r": "rstick",
  "dpad-up": "up", "dpad-down": "down", "dpad-left": "left", "dpad-right": "right",
};
