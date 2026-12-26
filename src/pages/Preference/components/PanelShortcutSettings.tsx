import { Switch } from "antd";
import { type FC, useState } from "react";
import { useTranslation } from "react-i18next";
import ShortcutRecorder from "@/components/ShortcutRecorder";
import { updateSettings } from "@/stores/settings";
import type { Shortcuts } from "@/types/settings";
import { log } from "@/utils/log";
import { panelBindings } from "@/utils/panelShortcuts";
import { formatRecordedShortcut } from "@/utils/shortcut";

const PanelShortcutSettings: FC<{ shortcuts: Shortcuts["window"] }> = ({
  shortcuts,
}) => {
  const { t } = useTranslation("preferences");
  const [saving, setSaving] = useState(false);
  const bindings = panelBindings(shortcuts);

  const save = async (
    id: string,
    patch: { enabled?: boolean; keys?: string },
  ) => {
    setSaving(true);
    try {
      await updateSettings({ shortcuts: { window: { [id]: patch } } });
    } catch (error) {
      log.warn("save panel shortcut failed", error);
      throw error;
    } finally {
      setSaving(false);
    }
  };

  return (
    <section className="rounded-2 border border-ant-border-secondary bg-ant-container p-4">
      <h2 className="mt-0 text-base">
        {t("schema.sections.panelShortcuts.title")}
      </h2>
      <p className="text-ant-secondary text-sm">
        {t("panelShortcuts.description")}
      </p>
      {bindings.map((binding) => {
        const title = t(`panelShortcuts.actions.${binding.id}`);
        const conflicts = bindings
          .filter((other) => {
            return other.id !== binding.id;
          })
          .flatMap((other) => {
            return other.activeKeys.map((value) => {
              return { label: t(`panelShortcuts.actions.${other.id}`), value };
            });
          });
        const handleEnabled = async (enabled: boolean) => {
          try {
            await save(binding.id, { enabled });
          } catch {
            // The command wrapper shows the error and the saved setting stays active.
          }
        };
        const handleKeys = (keys: string) => {
          return save(binding.id, { keys });
        };

        return (
          <div
            className="flex min-h-10 items-center justify-between gap-3 border-ant-split border-b py-1 last:border-b-0"
            key={binding.id}
          >
            <span className="text-sm">{title}</span>
            <div className="flex shrink-0 items-center gap-2">
              {binding.editable ? (
                <ShortcutRecorder
                  conflicts={conflicts}
                  disabled={saving || !binding.enabled}
                  onChange={handleKeys}
                  panel
                  value={binding.keys}
                />
              ) : (
                <kbd className="text-ant-secondary text-xs">
                  {formatRecordedShortcut(binding.keys)}
                </kbd>
              )}
              <Switch
                aria-label={title}
                checked={binding.enabled}
                disabled={saving}
                onChange={handleEnabled}
                size="small"
              />
            </div>
          </div>
        );
      })}
    </section>
  );
};

export default PanelShortcutSettings;
