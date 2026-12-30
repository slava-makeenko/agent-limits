import type { AccountView, AccountIdentity, Platform, ProviderKind } from "./api";
import { locale, t } from "./i18n";

const MINUTE = 60_000;
const DAY = 1440;

export function period(minutes: number) {
  const hours = minutes < DAY;
  const n = (minutes / (hours ? 60 : DAY)).toLocaleString(locale(), { maximumFractionDigits: 2 });
  return t(hours ? "hours" : "days", { n });
}

export function countdown(reset: number | null, now: number) {
  if (reset === null) return "—";
  if (reset <= now) return t("waiting");
  const minutes = Math.max(1, Math.floor((reset - now) / MINUTE));
  const hours = Math.floor(minutes / 60);
  if (!hours) return t("inMinutes", { m: minutes });
  if (minutes < DAY) return t("inHours", { h: hours, m: minutes % 60 });
  return t("inDays", { d: Math.floor(minutes / DAY), h: hours % 24 });
}

export function relativeTime(time: number | null, now: number) {
  if (time === null) return "—";
  const minutes = Math.floor((now - time) / MINUTE);
  if (minutes < 1) return t("justNow");
  if (minutes < 60) return t("minutesAgo", { n: minutes });
  if (minutes < DAY) return t("hoursAgo", { n: Math.floor(minutes / 60) });
  return t("daysAgo", { n: Math.floor(minutes / DAY) });
}

export function identity(info: AccountIdentity | null, full = false) {
  return info ? [info.email, info.plan, full && info.organization].filter(Boolean).join(" · ") : "";
}

export function tooltip(account: AccountView, now: number) {
  return [
    account.label,
    identity(account.identity, true),
    t("updated", { time: relativeTime(account.measuredAt, now) }),
    account.errorDetail,
    account.stale && t("outdated"),
  ]
    .filter(Boolean)
    .join("\n");
}

/** How to install a provider's CLI on this system. */
export function installHint(kind: ProviderKind, platform: Platform) {
  return t(kind === "claude" && platform === "windows" ? "install_claude_windows" : `install_${kind}`);
}
