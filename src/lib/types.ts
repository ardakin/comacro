export type PadKind = "xbox" | "ps4" | "ps5" | "generic";
export type Mode = "idle" | "correction" | "recording" | "playing";

/** Rust `PadState` ile aynı alanlar; stick'lerde +y yukarıdır. */
export interface PadState {
  buttons: number;
  lt: number;
  rt: number;
  lx: number;
  ly: number;
  rx: number;
  ry: number;
}

export const NEUTRAL: PadState = { buttons: 0, lt: 0, rt: 0, lx: 0, ly: 0, rx: 0, ry: 0 };

export interface PadInfo {
  id: number;
  name: string;
  kind: PadKind;
  path: string | null;
}

export interface Snapshot {
  pads: PadInfo[];
  selected: number | null;
  mode: Mode;
  correction: boolean;
  raw: PadState;
  out: PadState;
  driverOk: boolean;
  recordMs: number;
  hideAvailable: boolean;
  hidden: boolean;
  calibration: CalProgress | null;
}

export interface Frame {
  t_ms: number;
  state: PadState;
}

export interface Macro {
  version: number;
  name: string;
  created_at: string;
  duration_ms: number;
  frames: Frame[];
}

export type Repeat = "forever" | { times: number };

export interface StickCal {
  center_x: number;
  center_y: number;
  inner: number;
  outer: number;
  /** Her yönde ölçülen kenar; ölçülmediyse null. */
  range: number[] | null;
}

export interface PadCal {
  left: StickCal;
  right: StickCal;
}

export type CalStep = "rest" | "release" | "range";

export interface CalProgress {
  stick: 0 | 1;
  step: CalStep;
  progress: number;
  moved: boolean;
  /** Bırakılan yönler: sağ, yukarı, sol, aşağı. */
  released: [boolean, boolean, boolean, boolean];
  center: [number, number];
  edges: number[];
}

export interface Report {
  cal: StickCal;
  offset: number;
  noise: number;
  spread: number;
  edgeMin: number;
  edgeMax: number;
  errorBefore: number;
  errorAfter: number;
}

export interface Calibrated {
  stick: 0 | 1;
  report: Report;
}

export type Cmd =
  | { type: "select"; id: number }
  | { type: "correction"; on: boolean }
  | { type: "recordStart" }
  | { type: "recordStop" }
  | { type: "play"; mac: Macro; speed: number; repeat: Repeat }
  | { type: "stop" }
  | { type: "setCal"; cal: PadCal }
  | { type: "calibrate"; stick: 0 | 1 }
  | { type: "calibrateCancel" }
  | { type: "rumble"; low: number; high: number; ms: number }
  | { type: "checkDriver" };

export type RunnerEvent =
  | { type: "state"; data: Snapshot }
  | { type: "recorded"; data: Macro }
  | { type: "calibrated"; data: Calibrated }
  | { type: "error"; data: string };

export interface ProfileEntry {
  name: string;
  durationMs: number;
  broken: boolean;
}

export interface Loaded {
  name: string;
  mac: Macro;
  importedV1: boolean;
}

export type Theme = "dark" | "midnight" | "light";

export interface Settings {
  lang: "tr" | "en";
  theme: Theme;
  kindOverride: PadKind | null;
  hotkeys: { record: string; play: string; stop: string };
  cal: Record<string, PadCal>;
}
