import { ask, open, save } from "@tauri-apps/plugin-dialog";
import * as api from "./api";
import { t, type Key } from "./i18n";
import { pushFrame } from "./history";
import { nextName } from "./names";
import { NEUTRAL } from "./types";
import type {
  Calibrated, Frame, Macro, PadCal, PadKind, ProfileEntry, Repeat, RunnerEvent, Settings, Snapshot, StickCal,
} from "./types";

/** Kayıt sırasında girdi geçmişinde görünen süre. */
export const LIVE_WINDOW_MS = 8000;

class Live {
  /** Kaydın son LIVE_WINDOW_MS'lik kısmı; yalnız ekranda gösterilir. */
  frames = $state.raw<Frame[]>([]);
}
export const live = new Live();

function captureLive(next: Snapshot) {
  if (next.mode !== "recording") return;
  const frames = app.snapshot.mode === "recording" ? [...live.frames] : [];
  const before = frames.length;
  pushFrame(frames, next.recordMs, next.out);
  // Pencereden taşanları at; sol kenardaki basılı durum için bir önceki kalır.
  const from = next.recordMs - LIVE_WINDOW_MS;
  while (frames.length > 1 && frames[1]!.t_ms <= from) frames.shift();
  if (frames.length !== before || app.snapshot.mode !== "recording") live.frames = frames;
}

export const defaultStick = (): StickCal => ({ center_x: 0, center_y: 0, inner: 0.08, outer: 1, range: null });
const defaultCal = (): PadCal => ({ left: defaultStick(), right: defaultStick() });

export const app = $state({
  snapshot: {
    pads: [], selected: null, mode: "idle", correction: false,
    raw: NEUTRAL, out: NEUTRAL, driverOk: true, recordMs: 0, hideAvailable: false, hidden: false,
    calibration: null,
  } as Snapshot,
  settings: {
    lang: "tr", theme: "dark", kindOverride: null,
    hotkeys: { record: "F8", play: "F9", stop: "Escape" }, cal: {},
  } as Settings,
  profiles: [] as ProfileEntry[],
  current: null as Macro | null,
  /** Son kırpma/silme öncesi hâl. */
  undo: null as Macro | null,
  speed: 1,
  forever: true,
  times: 3,
  notices: [] as string[],
  /** Açık kalibrasyon sihirbazı. */
  wizard: null as { stick: 0 | 1; started: boolean; stopped: boolean } | null,
  /** Kaydedilmeyi bekleyen sonuç; motor bu sırada onu dener. */
  result: null as Calibrated | null,
});

export const tr = (key: Key, params?: Record<string, string | number>) => t(app.settings.lang, key, params);

export const pad = () => app.snapshot.pads.find((p) => p.id === app.snapshot.selected) ?? null;
export const padKind = (): PadKind => app.settings.kindOverride ?? pad()?.kind ?? "generic";
export const cal = (): PadCal => app.settings.cal[pad()?.name ?? ""] ?? defaultCal();

export function notify(message: string) {
  if (!app.notices.includes(message)) app.notices.push(message);
}

/** Tauri hataları düz metin döner; her çağrıyı bildirime bağlar. */
export async function guard(work: () => Promise<unknown>) {
  try {
    await work();
  } catch (e) {
    notify(String(e));
  }
}

async function refresh() {
  app.profiles = await api.listProfiles();
}

export async function select(name: string) {
  await guard(async () => {
    const loaded = await api.loadProfile(name);
    app.current = loaded.mac;
    app.undo = null;
    if (loaded.importedV1) notify(tr("importedV1"));
  });
}

async function onRecorded(mac: Macro) {
  await guard(async () => {
    await refresh();
    const name = nextName(app.settings.lang === "tr" ? "makro" : "macro", app.profiles.map((p) => p.name));
    const named = { ...mac, name, created_at: new Date().toISOString() };
    app.current = named;
    app.undo = null;
    await api.saveProfile(named);
    await refresh();
  });
}

export const toggleRecord = () =>
  guard(() => api.send({ type: app.snapshot.mode === "recording" ? "recordStop" : "recordStart" }));

export function togglePlay() {
  return guard(async () => {
    if (app.snapshot.mode === "playing") return api.send({ type: "stop" });
    if (!app.current) return notify(tr("noMacro"));
    const repeat: Repeat = app.forever ? "forever" : { times: Math.max(1, Math.round(app.times || 1)) };
    await api.send({ type: "play", mac: $state.snapshot(app.current), speed: app.speed, repeat });
  });
}

export async function renameCurrent(next: string) {
  const current = app.current;
  if (!current || !next.trim() || next === current.name) return;
  await guard(async () => {
    await api.renameProfile(current.name, next.trim());
    app.current = { ...current, name: next.trim() };
    await refresh();
  });
}

export async function duplicateCurrent() {
  const current = app.current;
  if (!current) return;
  await guard(async () => {
    const copy = await api.duplicateProfile(current.name);
    await refresh();
    await select(copy);
  });
}

export async function deleteProfile(name: string) {
  await guard(async () => {
    if (!(await ask(tr("confirmDelete", { name }), { kind: "warning" }))) return;
    await api.deleteProfile(name);
    if (app.current?.name === name) app.current = null;
    await refresh();
  });
}

const JSON_FILTER = [{ name: "JSON", extensions: ["json"] }];

export async function importFile() {
  await guard(async () => {
    const path = await open({ filters: JSON_FILTER, multiple: false });
    if (typeof path !== "string") return;
    const loaded = await api.importProfile(path);
    app.current = loaded.mac;
    app.undo = null;
    if (loaded.importedV1) notify(tr("importedV1"));
    await refresh();
  });
}

export async function exportCurrent() {
  const current = app.current;
  if (!current) return;
  await guard(async () => {
    const path = await save({ filters: JSON_FILTER, defaultPath: `${current.name}.json` });
    if (path) await api.exportProfile(current.name, path);
  });
}

export async function editRange(op: "keep" | "cut", startMs: number, endMs: number) {
  const current = app.current;
  if (!current) return;
  await guard(async () => {
    const edit = op === "keep" ? api.trimMacro : api.deleteRangeMacro;
    const before = $state.snapshot(current);
    const next = await edit(before, startMs, endMs);
    await api.saveProfile(next);
    app.undo = before;
    app.current = next;
    await refresh();
  });
}

export async function undoEdit() {
  const before = app.undo;
  if (!before) return;
  await guard(async () => {
    const mac = $state.snapshot(before);
    await api.saveProfile(mac);
    app.current = mac;
    app.undo = null;
    await refresh();
  });
}

export async function updateSettings(patch: Partial<Settings>): Promise<boolean> {
  const next = { ...$state.snapshot(app.settings), ...patch };
  try {
    await api.setSettings(next);
    app.settings = next;
    return true;
  } catch (e) {
    notify(String(e));
    return false;
  }
}

/** Seçili kumandanın kalibrasyonunu kaydeder ve motora yollar. */
export async function setCal(next: PadCal) {
  const name = pad()?.name;
  if (!name) return;
  await updateSettings({ cal: { ...$state.snapshot(app.settings.cal), [name]: next } });
  await guard(() => api.send({ type: "setCal", cal: next }));
}

export function openWizard(stick: 0 | 1) {
  app.wizard = { stick, started: false, stopped: false };
}

export function calibrate(stick: 0 | 1) {
  app.result = null;
  app.wizard = { stick, started: true, stopped: false };
  return guard(() => api.send({ type: "calibrate", stick }));
}

/** Kayıtlı kalibrasyonun üstüne ölçülen stick'i koyar. */
function withResult({ stick, report }: Calibrated): PadCal {
  return { ...$state.snapshot(cal()), [stick === 0 ? "left" : "right"]: $state.snapshot(report.cal) };
}

async function onCalibrated(result: Calibrated) {
  if (!app.wizard) return;
  app.result = result;
  await guard(() => api.send({ type: "setCal", cal: withResult(result) }));
}

export async function saveCalibration() {
  const result = app.result;
  if (!result) return;
  app.result = null;
  await setCal(withResult(result));
}

/** Sihirbazı kapatır; kaydedilmemiş sonuç varsa motoru kayıtlı ayara döndürür. */
export async function closeWizard() {
  const unsaved = app.result !== null;
  app.wizard = null;
  app.result = null;
  await guard(() => api.send({ type: "calibrateCancel" }));
  if (unsaved) await guard(() => api.send({ type: "setCal", cal: $state.snapshot(cal()) }));
}

function onRunner(event: RunnerEvent) {
  if (event.type === "state") {
    const before = pad()?.name;
    const running = app.snapshot.calibration !== null;
    captureLive(event.data);
    app.snapshot = event.data;
    const after = pad()?.name;
    // Kalibrasyon kumandaya aittir; kumanda değişince motora yenisi gider.
    if (after && after !== before) void guard(() => api.send({ type: "setCal", cal: $state.snapshot(cal()) }));
    if (after !== before) app.result = null;
    // Kumanda koptu ya da değişti: ölçüm sonuçsuz bitti.
    if (app.wizard?.started && !app.result && (after !== before || (running && !event.data.calibration))) {
      app.wizard.stopped = true;
    }
  } else if (event.type === "recorded") void onRecorded(event.data);
  else if (event.type === "calibrated") void onCalibrated(event.data);
  else notify(event.data);
}

/** Dinleyicileri kurar; kapatma işlevini döndürür. */
export function start(): () => void {
  const unlisten: Promise<() => void>[] = [];
  void guard(async () => {
    app.settings = await api.getSettings();
    // Ayarlar yüklenmeden dinlenirse kalibrasyon varsayılanla gider.
    unlisten.push(api.onRunner(onRunner));
    unlisten.push(api.onHotkey((action) => void (action === "record" ? toggleRecord() : togglePlay())));
    await refresh();
    for (const e of await api.startupErrors()) notify(e);
  });
  return () => unlisten.forEach((u) => void u.then((off) => off()));
}
