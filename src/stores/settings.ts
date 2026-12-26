import { listen } from "@tauri-apps/api/event";
import { proxy } from "valtio";

import {
  getSettings,
  resetSettings as invokeResetSettings,
  updateSettings as invokeUpdateSettings,
} from "@/commands";
import { TAURI_EVENT } from "@/constants/events";
import type { Settings, SettingsPatch } from "@/types/settings";

export const settingsState = proxy<Settings>({} as Settings);

export const settingsReady: Promise<void> = (async () => {
  await listen<Settings>(TAURI_EVENT.SETTINGS_UPDATED, (event) => {
    Object.assign(settingsState, event.payload);
  });

  const initial = await getSettings();

  Object.assign(settingsState, initial);
})();

export async function updateSettings(patch: SettingsPatch): Promise<Settings> {
  return invokeUpdateSettings(patch);
}

export async function resetSettings(): Promise<Settings> {
  return invokeResetSettings();
}
