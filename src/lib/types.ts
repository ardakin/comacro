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
