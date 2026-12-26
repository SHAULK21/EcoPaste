import { proxy } from "valtio";

interface ClipboardStatsState {
  total: number | null;
}

export const clipboardStatsState = proxy<ClipboardStatsState>({
  total: null,
});
