import { useEventListener, useLatest } from "ahooks";
import { TAURI_EVENT } from "@/constants/events";
import { settingsState } from "@/stores/settings";
import { isWinClipboardWindow } from "@/utils/is";
import { panelAction } from "@/utils/panelShortcuts";
import { useTauriListen } from "./useTauriListen";

type KeyboardEventType = "keydown" | "keyup";

const EDITABLE_GLOBAL_KEYBOARD_ATTRIBUTE = "data-allow-global-keyboard";
const EDITABLE_GLOBAL_KEYBOARD_SELECTOR = `[${EDITABLE_GLOBAL_KEYBOARD_ATTRIBUTE}="true"]`;

interface NavEventPayload {
  code?: string;
  type: KeyboardEventType;
  key: string;
  ctrlKey?: boolean;
  altKey?: boolean;
  metaKey?: boolean;
  repeat?: boolean;
  shiftKey?: boolean;
}

/**
 * 跨平台键盘事件监听 hook。
 *
 * macOS 与可聚焦窗口直接监听浏览器键盘事件；Windows 剪贴板窗口默认不可聚焦，
 * 导航键通常来自 Rust 低级钩子，但输入控件仍保留浏览器原生输入行为。
 */
export const useKeyboardEvent = (
  type: KeyboardEventType,
  handler: (event: KeyboardEvent) => void,
) => {
  const isWindowsClipboardWindow = isWinClipboardWindow();
  const handlerRef = useLatest(handler);

  const handleBrowserEvent = (event: KeyboardEvent) => {
    if (event.isComposing || event.key === "Process") return;
    const editableTarget = findEditableElement(event.target);
    if (editableTarget) {
      const action = panelAction(event, settingsState.shortcuts.window);
      if (!shouldHandoffEditableKeyboard(editableTarget, event, action)) return;
      if (
        isWindowsClipboardWindow &&
        (action === "paste" || action === "pasteNth")
      ) {
        editableTarget.blur();
      }
    }

    handlerRef.current(event);
  };

  useEventListener(type, handleBrowserEvent);

  useTauriListen<NavEventPayload>(TAURI_EVENT.KEYBOARD_NAV, (event) => {
    if (!isWindowsClipboardWindow) return;
    const { type: payloadType, ...rest } = event.payload;

    if (payloadType !== type || !rest.key) return;
    if (
      findEditableElement(document.activeElement) &&
      !(payloadType === "keyup" && rest.code === "Space")
    )
      return;

    handlerRef.current(
      new KeyboardEvent(payloadType, { cancelable: true, ...rest }),
    );
  });
};

function findEditableElement(target: EventTarget | null): HTMLElement | null {
  if (!(target instanceof Element)) return null;

  let element: Element | null = target;
  while (element) {
    if (element instanceof HTMLElement) {
      if (element.isContentEditable) return element;

      const tagName = element.tagName.toLowerCase();
      if (tagName === "input" || tagName === "textarea") return element;
    }

    element = element.parentElement;
  }

  return null;
}

function shouldHandoffEditableKeyboard(
  target: HTMLElement,
  event: KeyboardEvent,
  action: string | undefined,
) {
  if (!target.closest(EDITABLE_GLOBAL_KEYBOARD_SELECTOR)) return false;
  if (event.type === "keyup")
    return event.code === "Space" || event.key === "Control";

  if (
    target instanceof HTMLInputElement &&
    target.selectionStart !== target.selectionEnd &&
    action === "copy"
  )
    return false;
  if (
    action === "paste" &&
    (event.ctrlKey || event.metaKey) &&
    event.key.toLowerCase() === "v"
  )
    return false;
  if (action === "delete" && ["Backspace", "Delete"].includes(event.key)) {
    return target instanceof HTMLInputElement && target.value === "";
  }
  if (action === "preview")
    return target instanceof HTMLInputElement && target.value === "";
  if (
    ["jumpFirst", "jumpLast"].includes(action ?? "") &&
    !event.ctrlKey &&
    !event.metaKey
  )
    return false;
  return action !== void 0;
}
