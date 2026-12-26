import {
  debug as pluginDebug,
  error as pluginError,
  info as pluginInfo,
  warn as pluginWarn,
} from "@tauri-apps/plugin-log";

import { isDev } from "./is";

type Payload = unknown;
type Level = "debug" | "info" | "warn" | "error";

function format(message: string, payload?: Payload): string {
  if (payload === void 0) return message;

  if (payload instanceof Error) {
    return `${message}: ${payload.stack ?? payload.message}`;
  }

  try {
    return `${message}: ${JSON.stringify(payload)}`;
  } catch {
    return `${message}: ${String(payload)}`;
  }
}

function devConsole(level: Level, message: string, payload?: Payload): void {
  if (!isDev) return;

  const args: unknown[] = payload === void 0 ? [message] : [message, payload];

  // biome-ignore lint/suspicious/noConsole: dev-only console mirror for log channel
  console[level](...args);
}

async function safe(
  fn: (msg: string) => Promise<void>,
  msg: string,
): Promise<void> {
  try {
    await fn(msg);
  } catch {
    // biome-ignore lint/suspicious/noConsole: log channel fallback
    console.error("[log fallback]", msg);
  }
}

export const log = {
  debug: (message: string, payload?: Payload) => {
    devConsole("debug", message, payload);
    safe(pluginDebug, format(message, payload));
  },
  error: (message: string, payload?: Payload) => {
    devConsole("error", message, payload);
    safe(pluginError, format(message, payload));
  },
  info: (message: string, payload?: Payload) => {
    devConsole("info", message, payload);
    safe(pluginInfo, format(message, payload));
  },
  warn: (message: string, payload?: Payload) => {
    devConsole("warn", message, payload);
    safe(pluginWarn, format(message, payload));
  },
};
