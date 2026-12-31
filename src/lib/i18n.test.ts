import { describe, expect, test } from "vitest";
import { messages, t } from "./i18n";

describe("i18n", () => {
  test("tr ve en aynı anahtarlara sahip", () => {
    expect(Object.keys(messages.en).sort()).toEqual(Object.keys(messages.tr).sort());
  });
  test("boş metin yok", () => {
    for (const table of Object.values(messages)) {
      for (const value of Object.values(table)) expect(value.trim()).not.toBe("");
    }
  });
  test("yer tutucu doldurulur", () => {
    expect(t("tr", "confirmDelete", { name: "drift" })).toContain("drift");
  });
});
