import type { AccountView, WindowView } from "../api";

export function pools(windows: WindowView[]) {
  const groups = new Map<string | null, WindowView[]>([[null, []]]);
  for (const window of windows) {
    if (!groups.has(window.group)) groups.set(window.group, []);
    groups.get(window.group)!.push(window);
  }
  return [...groups].filter(([, windows]) => windows.length);
}

export function current(window: WindowView, now: number) {
  return window.current && (window.resetsAt === null || window.resetsAt > now);
}

export function tone(account: AccountView, window: WindowView, now: number) {
  if (account.stale || account.status === "error" || !current(window, now)) return "dim";
  return window.level === "normal" ? account.kind : window.level;
}

export function newest(accounts: AccountView[]) {
  let latest: number | null = null;
  for (const { measuredAt } of accounts) {
    if (measuredAt !== null && (latest === null || measuredAt > latest)) latest = measuredAt;
  }
  return latest;
}
