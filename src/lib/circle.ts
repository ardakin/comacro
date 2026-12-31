import type { Report } from "./types";

/** Rust `DIRECTIONS` ile aynı. */
export const DIRECTIONS = 32;
const EDGE_MIN = 0.5;

export const emptyEdges = (): number[] => Array(DIRECTIONS).fill(0);

/** Noktayı yönünün en uzak değeri olarak işler; değişiklik yoksa aynı diziyi döndürür. */
export function sweep(edges: number[], x: number, y: number): number[] {
  const r = Math.hypot(x, y);
  const turn = Math.atan2(y, x) / (2 * Math.PI);
  const i = Math.round((turn + 1) * DIRECTIONS) % DIRECTIONS;
  if (r < EDGE_MIN || r <= edges[i]!) return edges;
  return edges.with(i, r);
}

/** `error`: kenarın tam daireden ortalama sapması; her yön görülmeden null. */
export function circularity(edges: number[]): { coverage: number; error: number | null } {
  const coverage = edges.filter((e) => e > 0).length / DIRECTIONS;
  const error = edges.reduce((sum, e) => sum + Math.abs(e - 1), 0) / DIRECTIONS;
  return { coverage, error: coverage === 1 ? error : null };
}

/** Kenar noktaları, çizim yönünde (+y aşağı); ölçülmeyen yönler atlanır. */
export const outline = (edges: number[], cx = 0, cy = 0): string =>
  edges
    .flatMap((e, i) => {
      const a = (i / DIRECTIONS) * 2 * Math.PI;
      return e > 0 ? [`${(cx + Math.cos(a) * e).toFixed(4)},${(-cy - Math.sin(a) * e).toFixed(4)}`] : [];
    })
    .join(" ");

export type Health = "good" | "light" | "worn";
/** Stick'in durduğu yerin sıfırdan en büyük uzaklığına göre. */
export function health(r: Pick<Report, "offset" | "spread">): Health {
  const worst = r.offset + r.spread;
  return worst < 0.06 ? "good" : worst < 0.15 ? "light" : "worn";
}
