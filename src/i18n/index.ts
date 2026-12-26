import i18n from "i18next";
import { initReactI18next } from "react-i18next";
import clipboardEnUS from "@/locales/en-US/clipboard.json";
import commandsEnUS from "@/locales/en-US/commands.json";
import commonEnUS from "@/locales/en-US/common.json";
import onboardingEnUS from "@/locales/en-US/onboarding.json";
import preferencesEnUS from "@/locales/en-US/preferences.json";
import previewEnUS from "@/locales/en-US/preview.json";
import updateEnUS from "@/locales/en-US/update.json";
import clipboardRuRU from "@/locales/ru-RU/clipboard.json";
import commandsRuRU from "@/locales/ru-RU/commands.json";
import commonRuRU from "@/locales/ru-RU/common.json";
import onboardingRuRU from "@/locales/ru-RU/onboarding.json";
import preferencesRuRU from "@/locales/ru-RU/preferences.json";
import previewRuRU from "@/locales/ru-RU/preview.json";
import updateRuRU from "@/locales/ru-RU/update.json";
import clipboardUkUA from "@/locales/uk-UA/clipboard.json";
import commandsUkUA from "@/locales/uk-UA/commands.json";
import commonUkUA from "@/locales/uk-UA/common.json";
import onboardingUkUA from "@/locales/uk-UA/onboarding.json";
import preferencesUkUA from "@/locales/uk-UA/preferences.json";
import previewUkUA from "@/locales/uk-UA/preview.json";
import updateUkUA from "@/locales/uk-UA/update.json";
import type { Language } from "@/types/settings";

export const DEFAULT_LANGUAGE: Language = "en-US";
export const I18N_NAMESPACES = [
  "common",
  "commands",
  "clipboard",
  "onboarding",
  "preferences",
  "preview",
  "update",
] as const;

void i18n.use(initReactI18next).init({
  defaultNS: "common",
  fallbackLng: DEFAULT_LANGUAGE,
  interpolation: {
    escapeValue: false,
  },
  lng: DEFAULT_LANGUAGE,
  ns: I18N_NAMESPACES,
  resources: {
    "en-US": {
      clipboard: clipboardEnUS,
      commands: commandsEnUS,
      common: commonEnUS,
      onboarding: onboardingEnUS,
      preferences: preferencesEnUS,
      preview: previewEnUS,
      update: updateEnUS,
    },
    "ru-RU": {
      clipboard: clipboardRuRU,
      commands: commandsRuRU,
      common: commonRuRU,
      onboarding: onboardingRuRU,
      preferences: preferencesRuRU,
      preview: previewRuRU,
      update: updateRuRU,
    },
    "uk-UA": {
      clipboard: clipboardUkUA,
      commands: commandsUkUA,
      common: commonUkUA,
      onboarding: onboardingUkUA,
      preferences: preferencesUkUA,
      preview: previewUkUA,
      update: updateUkUA,
    },
  },
});

export default i18n;
