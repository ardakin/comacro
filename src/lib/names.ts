/** "makro 1", "makro 2"... Windows dosya adları büyük/küçük harf ayırmaz. */
export function nextName(base: string, taken: string[]): string {
  const used = new Set(taken.map((n) => n.toLowerCase()));
  let n = 1;
  while (used.has(`${base} ${n}`.toLowerCase())) n += 1;
  return `${base} ${n}`;
}
