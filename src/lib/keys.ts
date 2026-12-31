type Pressed = Pick<KeyboardEvent, "code" | "ctrlKey" | "altKey" | "shiftKey" | "metaKey">;

const MODIFIER = /^(Control|Alt|Shift|Meta)(Left|Right)$/;
/** Yazı yazmayı bozmadan tek başına kısayol olabilen tuşlar. */
const ALONE = /^(F\d+|Escape|Insert|Home|End|PageUp|PageDown|Pause|ScrollLock|Numpad\w+)$/;

/** Basılan tuşun kısayol yazımı, ör. `Control+Shift+KeyM`. Yalnız değiştirici basılıysa null. */
export function shortcut(e: Pressed): string | null {
  if (!e.code || MODIFIER.test(e.code)) return null;
  return [e.ctrlKey && "Control", e.altKey && "Alt", e.shiftKey && "Shift", e.metaKey && "Super", e.code]
    .filter(Boolean)
    .join("+");
}

/** Genel kısayol tuşu her uygulamadan çalar; düz harf seçilirse o harf artık yazılamaz. */
export function blocksTyping(keys: string): boolean {
  const parts = keys.split("+");
  return !ALONE.test(parts.at(-1)!) && !parts.some((p) => p === "Control" || p === "Alt" || p === "Super");
}

const NAMES: Record<string, string> = {
  Control: "Ctrl", Super: "Win", Escape: "Esc", ArrowUp: "↑", ArrowDown: "↓", ArrowLeft: "←", ArrowRight: "→",
  PageUp: "PgUp", PageDown: "PgDn",
};

export const keyLabel = (keys: string): string =>
  keys
    .split("+")
    .map((k) => NAMES[k] ?? k.replace(/^(Key|Digit)(?=.$)/, "").replace(/^Numpad/, "Num "))
    .join(" + ");
