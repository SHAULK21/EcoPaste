import type { FC, ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useSnapshot } from "valtio";
import ScrollArea from "@/components/ScrollArea";
import { settingsState } from "@/stores/settings";
import { panelBindings } from "@/utils/panelShortcuts";
import { getShortcutKeyDisplays } from "@/utils/shortcut";

/**
 * 单个按键徽标：灰底圆角小方块，配合 monospace 显示符号或字母。
 */
const Kbd: FC<{ children: ReactNode }> = (props) => {
  const { children } = props;

  return (
    <span className="inline-flex h-6 min-w-6 items-center justify-center rounded-1.5 bg-ant-fill-secondary px-1.5 font-mono text-ant-secondary text-xs">
      {children}
    </span>
  );
};

/**
 * 快捷键速查面板：列出当前剪贴板窗口已支持的所有键盘操作；
 * 仅渲染纯文本与按键徽标，不绑定真实事件。
 */
const ShortcutList: FC = () => {
  const { t } = useTranslation("preferences");
  const settings = useSnapshot(settingsState);
  const shortcuts = panelBindings(settings.shortcuts.window).filter(
    (item) => item.enabled,
  );

  return (
    <ScrollArea
      className="-mx-3 max-h-120 w-72 px-3"
      contentClassName="flex flex-col gap-1"
    >
      {shortcuts.map((item) => (
        <div
          className="flex items-center justify-between gap-3 px-1 py-1"
          key={item.id}
        >
          <span className="text-sm">
            {t(`panelShortcuts.actions.${item.id}`)}
          </span>

          <div className="flex items-center gap-1">
            {getShortcutKeyDisplays(item.keys).map((key, index) => (
              // biome-ignore lint/suspicious/noArrayIndexKey: 静态序列且不会重排
              <Kbd key={index}>{key}</Kbd>
            ))}
          </div>
        </div>
      ))}
    </ScrollArea>
  );
};

export default ShortcutList;
