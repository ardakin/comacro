import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { Cmd, Loaded, Macro, ProfileEntry, RunnerEvent, Settings } from "./types";

export const send = (cmd: Cmd) => invoke<void>("send_cmd", { cmd });
export const startupErrors = () => invoke<string[]>("startup_errors");

export const onRunner = (fn: (event: RunnerEvent) => void) =>
  listen<RunnerEvent>("runner", (e) => fn(e.payload));
export const onHotkey = (fn: (action: "record" | "play") => void) =>
  listen<"record" | "play">("hotkey", (e) => fn(e.payload));

export const listProfiles = () => invoke<ProfileEntry[]>("list_profiles");
export const loadProfile = (name: string) => invoke<Loaded>("load_profile", { name });
export const saveProfile = (mac: Macro) => invoke<void>("save_profile", { mac });
export const renameProfile = (old: string, next: string) => invoke<void>("rename_profile", { old, new: next });
export const duplicateProfile = (name: string) => invoke<string>("duplicate_profile", { name });
export const deleteProfile = (name: string) => invoke<void>("delete_profile", { name });
export const importProfile = (path: string) => invoke<Loaded>("import_profile", { path });
export const exportProfile = (name: string, path: string) => invoke<void>("export_profile", { name, path });
export const trimMacro = (mac: Macro, startMs: number, endMs: number) =>
  invoke<Macro>("trim_macro", { mac, startMs, endMs });
export const deleteRangeMacro = (mac: Macro, startMs: number, endMs: number) =>
  invoke<Macro>("delete_range_macro", { mac, startMs, endMs });

export const getSettings = () => invoke<Settings>("get_settings");
export const setSettings = (settings: Settings) => invoke<void>("set_settings", { settings });
/** Yeni kısayol seçilirken kayıtlı kısayolları bırakır (`true`) ve geri alır (`false`). */
export const captureHotkey = (on: boolean) => invoke<void>("capture_hotkey", { on });
