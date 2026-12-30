import { describe, expect, test } from "vitest";
import { nextName } from "./names";

describe("nextName", () => {
  test("ilk boş numarayı verir", () => {
    expect(nextName("makro", [])).toBe("makro 1");
    expect(nextName("makro", ["Makro 1", "makro 2", "drift"])).toBe("makro 3");
  });
});
