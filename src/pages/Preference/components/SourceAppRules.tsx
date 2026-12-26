import { Button, Checkbox, Modal, Select } from "antd";
import type { FC } from "react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSnapshot } from "valtio";
import { updateSettings } from "@/stores/settings";
import { sourceAppsState } from "@/stores/sourceApps";
import type { Filters, SourceAppRule } from "@/types/settings";
import { log } from "@/utils/log";

const rules: readonly SourceAppRule[] = [
  "blockCapture",
  "copyPlain",
  "pastePlain",
  "skipSensitive",
  "blockWake",
];

const SourceAppRules: FC<{ filters: Filters }> = ({ filters }) => {
  const { t } = useTranslation(["preferences", "common"]);
  const { apps, loading } = useSnapshot(sourceAppsState);
  const [open, setOpen] = useState(false);
  const [selectedApp, setSelectedApp] = useState<string>();
  const [draft, setDraft] = useState<SourceAppRule[]>([]);
  const [saving, setSaving] = useState(false);
  const appsById = new Map(
    apps.map((app) => {
      return [app.id, app.name] as const;
    }),
  );
  const appIds = new Set([
    ...appsById.keys(),
    ...Object.keys(filters.appRules),
    ...filters.excludedAppIds,
  ]);
  const options = Array.from(appIds, (id) => {
    return { label: appsById.get(id) ?? id, value: id };
  }).sort((left, right) => {
    return left.label.localeCompare(right.label);
  });
  const excluded =
    selectedApp !== void 0 && filters.excludedAppIds.includes(selectedApp);
  const blocksCapture = excluded || draft.includes("blockCapture");

  const handleOpen = () => {
    setSelectedApp(void 0);
    setDraft([]);
    setOpen(true);
  };

  const handleSelect = (id: string) => {
    setSelectedApp(id);
    setDraft(filters.appRules[id] ?? []);
  };

  const handleRulesChange = (nextRules: SourceAppRule[]) => {
    setDraft(
      nextRules.filter((rule) => {
        return (
          !excluded || rule !== "blockCapture" || draft.includes("blockCapture")
        );
      }),
    );
  };

  const handleSave = async () => {
    if (!selectedApp) return;
    setSaving(true);
    try {
      await updateSettings({
        clipboard: { filters: { appRules: { [selectedApp]: draft } } },
      });
      setOpen(false);
    } catch (error) {
      log.warn("save source app rules failed", error);
    } finally {
      setSaving(false);
    }
  };

  const handleCancel = () => {
    setOpen(false);
  };

  return (
    <>
      <div className="mb-3 flex justify-end">
        <Button onClick={handleOpen}>
          {t("schema.settings.source.appRules.title")}
        </Button>
      </div>
      <Modal
        cancelText={t("common:actions.cancel")}
        closable={!saving}
        confirmLoading={saving}
        keyboard={!saving}
        maskClosable={!saving}
        okButtonProps={{ disabled: !selectedApp }}
        okText={t("common:actions.save")}
        onCancel={handleCancel}
        onOk={handleSave}
        open={open}
        title={t("schema.settings.source.appRules.title")}
      >
        <Select
          aria-label={t("schema.settings.source.appRules.chooseApp")}
          className="mb-4 w-full"
          disabled={saving}
          loading={loading}
          onChange={handleSelect}
          options={options}
          placeholder={t("schema.settings.source.appRules.chooseApp")}
          showSearch={{ optionFilterProp: "label" }}
          value={selectedApp}
        />
        {selectedApp && (
          <Checkbox.Group<SourceAppRule>
            className="flex flex-col gap-3"
            disabled={saving}
            onChange={handleRulesChange}
            options={rules.map((rule) => {
              return {
                disabled:
                  (rule === "blockCapture" && excluded) ||
                  (blocksCapture &&
                    (rule === "copyPlain" || rule === "skipSensitive")),
                label: t(`schema.settings.source.appRules.${rule}`),
                value: rule,
              };
            })}
            value={
              excluded
                ? [...new Set([...draft, "blockCapture" as const])]
                : draft
            }
          />
        )}
        {excluded && (
          <p className="mt-3 mb-0 text-ant-secondary text-sm">
            {t("schema.settings.source.appRules.excluded")}
          </p>
        )}
      </Modal>
    </>
  );
};

export default SourceAppRules;
