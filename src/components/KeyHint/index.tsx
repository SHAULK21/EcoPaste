import type { FC, ReactNode } from "react";
import { useKeyboardEvent } from "@/hooks/useKeyboardEvent";
import { settingsState } from "@/stores/settings";
import { isMac } from "@/utils/is";
import { panelAction } from "@/utils/panelShortcuts";

interface KeyHintProps {
  iconName?: string;
  children?: ReactNode;
  hintKey: string;
  onKeyPress?: (event: KeyboardEvent) => void;
}

const actionByKey: Record<string, string> = {
  F: "search",
  K: "shortcutHelp",
  N: "newGroup",
  P: "pinWindow",
};

const KeyHint: FC<KeyHintProps> = ({
  hintKey,
  onKeyPress,
  iconName,
  children,
}) => {
  const handleKeyDown = (event: KeyboardEvent) => {
    if (!onKeyPress || event.repeat || event.defaultPrevented) return;
    const action = panelAction(event, settingsState.shortcuts.window);
    const modifier = isMac ? event.metaKey : event.ctrlKey;
    const matched = actionByKey[hintKey]
      ? actionByKey[hintKey] === action
      : !action &&
        modifier &&
        !event.altKey &&
        !event.shiftKey &&
        event.key === hintKey;
    if (!matched) return;
    event.preventDefault();
    onKeyPress(event);
  };
  useKeyboardEvent("keydown", handleKeyDown);
  return iconName ? <i className={iconName} /> : children;
};

export default KeyHint;
