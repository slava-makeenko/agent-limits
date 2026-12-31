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

/** What the fixed state cell of an account row shows. */
export type Mark = "fine" | "warning" | "critical" | "stale" | "error" | "busy" | "off";

export function mark(account: AccountView, now: number): Mark {
  if (account.refreshing) return "busy";
  if (account.status === "error") return "error";
  if (account.status !== "ok") return "off";
  if (account.stale) return "stale";
  const levels = account.windows.filter((w) => current(w, now)).map((w) => w.level);
  if (levels.includes("critical")) return "critical";
  if (levels.includes("warning")) return "warning";
  return "fine";
}

/** The window an account's encoder shows, while its number still holds. */
export function headline(account: AccountView, now: number) {
  const window = account.headline;
  return window && account.windows.length && current(window, now) ? window : null;
}

/** The next thing to happen: the soonest reset of a low window, else the soonest reset. */
export function nextEvent(accounts: AccountView[], now: number) {
  const due = accounts.flatMap((account) =>
    account.status === "ok" && !account.stale
      ? account.windows
          .filter((window) => current(window, now) && window.resetsAt !== null)
          .map((window) => ({ account, window }))
      : [],
  );
  const low = due.filter(({ window }) => window.level !== "normal");
  const pool = low.length ? low : due;
  let next: (typeof pool)[number] | null = null;
  for (const item of pool) {
    if (!next || item.window.resetsAt! < next.window.resetsAt!) next = item;
  }
  return next;
}

/**
 * The account whose encoder sits on the reversed plate: the single lowest number shown.
 * None on a tie (by the rounded numbers on screen), with fewer than two fresh readings, or
 * when the lowest is stale or failed.
 */
export function lowest(accounts: AccountView[], now: number) {
  const shown = accounts
    .filter((account) => !account.stale && account.status !== "error")
    .map((account) => ({ id: account.id, window: headline(account, now) }))
    .filter((item) => item.window)
    .map((item) => ({ id: item.id, value: Math.round(item.window!.remainingPercent) }));
  if (shown.length < 2) return null;
  const min = Math.min(...shown.map((item) => item.value));
  const at = shown.filter((item) => item.value === min);
  return at.length === 1 ? at[0]!.id : null;
}
