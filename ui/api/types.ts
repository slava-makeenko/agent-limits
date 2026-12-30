// The contract between the Rust core and the UI. Every type here mirrors a serde DTO in
// src-tauri/src/dto.rs (camelCase on the wire). Change both sides together.

export type ProviderKind = "codex" | "claude" | "antigravity";

/** How worrying the remaining share is: thresholds come from Settings. */
export type Level = "normal" | "warning" | "critical";

/**
 * Outcome of the last read of an account.
 * - ok: numbers are fresh enough to trust
 * - loading: never read yet, first read in progress
 * - signedOut: the CLI has no sign-in for this account
 * - notInstalled: the provider's CLI was not found
 * - noData: signed in, but the provider reported no subscription limits
 * - error: anything else; `errorDetail` holds a short technical reason
 */
export type AccountStatus = "ok" | "loading" | "signedOut" | "notInstalled" | "noData" | "error";

export interface WindowView {
  /** Pool the window belongs to: an Antigravity model group, a scoped Claude limit. */
  group: string | null;
  /** Window length: 300 = 5 h, 10080 = 7 d. */
  minutes: number;
  /** Share left, 0–100. */
  remainingPercent: number;
  /** When the window starts over, Unix milliseconds. */
  resetsAt: number | null;
  /** False once the window has started over since it was measured: show "—", not the number. */
  current: boolean;
  level: Level;
}

export interface AccountIdentity {
  email: string | null;
  plan: string | null;
  organization: string | null;
}

export interface AccountView {
  id: string;
  kind: ProviderKind;
  /** Name to show: the custom one, or the provider name. */
  label: string;
  /** Name the person gave, null for the default. */
  customLabel: string | null;
  /** CLI config folder of this sign-in; null = the CLI's default folder. */
  home: string | null;
  enabled: boolean;
  inTray: boolean;
  status: AccountStatus;
  errorDetail: string | null;
  refreshing: boolean;
  /** The numbers are old or the last read failed: dim them. */
  stale: boolean;
  /** When the shown numbers were measured, Unix milliseconds. */
  measuredAt: number | null;
  identity: AccountIdentity | null;
  /** Main pool first (5 h, then 7 d), then grouped pools in provider order. */
  windows: WindowView[];
  /** The window that sums the account up (menu bar number), by Settings.headline. */
  headline: WindowView | null;
}

export type Language = "system" | "en" | "ru";
export type TrayMode = "perAccount" | "combined";
export type HeadlineRule = "tightest" | "short";
/** The look of the panel and the settings window. */
export type Theme = "glass" | "classic" | "encoder";

export interface NotificationSettings {
  enabled: boolean;
  warning: boolean;
  critical: boolean;
  restored: boolean;
}

export interface Settings {
  language: Language;
  /** Remaining percent at or below which a window is "warning". Default 30. */
  warningThreshold: number;
  /** Remaining percent at or below which a window is "critical". Must be < warning. Default 10. */
  criticalThreshold: number;
  notifications: NotificationSettings;
  /** perAccount: an entry per account in the menu bar / one tray icon each; combined: one. */
  trayMode: TrayMode;
  headline: HeadlineRule;
  /** glass (default): minimal rows on the system glass; classic: the first look; encoder. */
  theme: Theme;
  launchAtLogin: boolean;
  onboardingCompleted: boolean;
}

export type Platform = "macos" | "windows" | "linux";

export interface AppState {
  accounts: AccountView[];
  settings: Settings;
  platform: Platform;
  version: string;
}

export interface ProviderAvailability {
  kind: ProviderKind;
  installed: boolean;
  /** Where the CLI was found. */
  path: string | null;
  supportsMultipleAccounts: boolean;
}

/** A sign-in found on disk during onboarding or a rescan. */
export interface DiscoveredAccount {
  kind: ProviderKind;
  /** Config folder; null = the CLI's default folder. */
  home: string | null;
  /** A name found next to it (for example given in Herdr). */
  suggestedLabel: string | null;
  signedIn: boolean;
  email: string | null;
  /** Already watched: show it, but checked and disabled. */
  alreadyAdded: boolean;
}

export interface Discovery {
  providers: ProviderAvailability[];
  accounts: DiscoveredAccount[];
}

export interface ImportRequest {
  kind: ProviderKind;
  home: string | null;
  label: string | null;
}

export interface AccountPatch {
  enabled?: boolean;
  inTray?: boolean;
}

/** Progress of a sign-in started by `addAccount` or `signIn`. */
export type LoginEvent =
  | { accountId: string; phase: "started" }
  /** The sign-in page; offer to open or copy it in case the browser did not open by itself. */
  | { accountId: string; phase: "url"; url: string }
  | { accountId: string; phase: "succeeded" }
  | { accountId: string; phase: "failed"; message: string }
  | { accountId: string; phase: "cancelled" };

export interface UpdateInfo {
  version: string;
  notes: string | null;
}

export type SettingsSection = "accounts" | "general" | "about";
