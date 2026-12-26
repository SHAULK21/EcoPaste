import definitions from "@/constants/panelShortcuts.json";
import type { Shortcuts } from "@/types/settings";
import { isMac } from "@/utils/is";
import { buildShortcutPreviewFromEvent } from "@/utils/shortcut";

export const panelShortcuts = definitions;
export function primaryKeys(keys: string) {
  return keys.replace("Primary", isMac ? "Command" : "Control");
}

export function normalizePanelKeys(keys: string) {
  const parts = primaryKeys(keys)
    .toLowerCase()
    .split("+")
    .map((key) => {
      return key.trim();
    });
  const key = parts.pop() ?? "";
  const aliases: Record<string, string> = {
    cmd: "command",
    ctrl: "control",
    meta: "command",
    option: "alt",
    super: "command",
    win: "command",
  };
  const modifiers = parts.map((modifier) => {
    return aliases[modifier] ?? modifier;
  });
  return [
    ...["command", "control", "alt", "shift"].filter((modifier) => {
      return modifiers.includes(modifier);
    }),
    key === "esc" ? "escape" : key,
  ].join("+");
}

export function panelBindings(shortcuts: Shortcuts["window"]) {
  return panelShortcuts.map((definition) => {
    const binding = shortcuts[definition.id];
    const keys = definition.editable
      ? (binding?.keys ?? definition.keys)
      : definition.keys;
    return {
      ...definition,
      activeKeys:
        definition.id === "pasteNth"
          ? Array.from({ length: 10 }, (_, index) =>
              normalizePanelKeys(`Primary+${index}`),
            )
          : [
              keys,
              ...(normalizePanelKeys(keys) ===
              normalizePanelKeys(definition.keys)
                ? (definition.aliases ?? [])
                : []),
            ].map(normalizePanelKeys),
      enabled: binding?.enabled ?? true,
      keys: primaryKeys(keys),
    };
  });
}

export function panelAction(
  event: KeyboardEvent,
  shortcuts: Shortcuts["window"],
) {
  if (
    event.isComposing ||
    event.key === "Process" ||
    event.getModifierState("AltGraph")
  )
    return;
  const value = buildShortcutPreviewFromEvent(event);
  if (!value) return;
  const keys = normalizePanelKeys(value);
  return panelBindings(shortcuts).find((binding) => {
    return binding.enabled && binding.activeKeys.includes(keys);
  })?.id;
}
