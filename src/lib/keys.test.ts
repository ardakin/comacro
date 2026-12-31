import { describe, expect, it } from "vitest";
import { blocksTyping, keyLabel, shortcut } from "./keys";

const press = (code: string, mods: Partial<Record<"ctrlKey" | "altKey" | "shiftKey" | "metaKey", boolean>> = {}) => ({
  code, ctrlKey: false, altKey: false, shiftKey: false, metaKey: false, ...mods,
});

describe("hotkey capture", () => {
  it("turns a key press into a shortcut", () => {
    expect(shortcut(press("F8"))).toBe("F8");
    expect(shortcut(press("KeyM", { ctrlKey: true, shiftKey: true }))).toBe("Control+Shift+KeyM");
  });
  it("waits while only a modifier is held", () => {
    expect(shortcut(press("ControlLeft", { ctrlKey: true }))).toBeNull();
    expect(shortcut(press("AltRight", { altKey: true }))).toBeNull();
  });
  it("spots shortcuts that would swallow normal typing", () => {
    expect(["KeyA", "Shift+KeyA", "Space", "Enter"].every(blocksTyping)).toBe(true);
    expect(["F8", "Escape", "Control+KeyA", "Alt+Space", "Numpad1"].some(blocksTyping)).toBe(false);
  });
  it("shows readable names", () => {
    expect(keyLabel("Control+Shift+KeyM")).toBe("Ctrl + Shift + M");
    expect(keyLabel("Escape")).toBe("Esc");
    expect(keyLabel("Digit1")).toBe("1");
    expect(keyLabel("Numpad1")).toBe("Num 1");
    expect(keyLabel("F8")).toBe("F8");
  });
});
