import { describe, expect, it } from "vitest";
import { circularity, DIRECTIONS, emptyEdges, health, outline, sweep } from "./circle";

function turn(radius: number, share = 1) {
  let edges = emptyEdges();
  for (let i = 0; i < 360 * share; i++) {
    const a = (i * Math.PI) / 180;
    edges = sweep(edges, Math.cos(a) * radius, Math.sin(a) * radius);
  }
  return edges;
}

describe("circularity test", () => {
  it("a perfect circle has no error", () => {
    expect(circularity(turn(1)).error).toBeCloseTo(0, 5);
  });
  it("measures how far the edge is from a circle", () => {
    expect(circularity(turn(0.9)).error).toBeCloseTo(0.1, 5);
    expect(circularity(turn(1.1)).error).toBeCloseTo(0.1, 5);
  });
  it("gives no result before every direction is seen", () => {
    const half = circularity(turn(1, 0.5));
    expect(half.error).toBeNull();
    expect(half.coverage).toBeGreaterThan(0.4);
    expect(half.coverage).toBeLessThan(0.6);
  });
  it("ignores a stick near the center and smaller values", () => {
    const edges = turn(1);
    expect(sweep(edges, 0.2, 0)).toBe(edges);
    expect(sweep(edges, 0.8, 0)).toBe(edges);
  });
  it("draws up as up", () => {
    const edges = emptyEdges().with(DIRECTIONS / 4, 1);
    expect(outline(edges)).toBe("0.0000,-1.0000");
    expect(outline(edges, 0, 0.1)).toBe("0.0000,-1.1000");
  });
  it("rates the stick by where it comes to rest", () => {
    expect(health({ offset: 0.01, spread: 0.02 })).toBe("good");
    expect(health({ offset: 0.08, spread: 0.02 })).toBe("light");
    expect(health({ offset: 0.1, spread: 0.1 })).toBe("worn");
  });
});
