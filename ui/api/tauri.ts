import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

import type { Backend, WindowKind } from "./backend";
import type { AppState, LoginEvent, SettingsSection } from "./types";

const subscribe = async <T>(event: string, listener: (payload: T) => void) => {
  const unlisten = await listen<T>(event, (e) => listener(e.payload));
  return () => unlisten();
};

export const tauriBackend: Backend = {
  getState: () => invoke("get_state"),
  refresh: (accountId) => invoke("refresh", { accountId: accountId ?? null }),
  panelOpened: () => invoke("panel_opened"),
  hidePanel: () => invoke("hide_panel"),
  fitPanel: (height) => invoke("fit_panel", { height }),
  openSettings: (section) => invoke("open_settings", { section: section ?? null }),
  openUsagePage: (kind) => invoke("open_usage_page", { kind }),
  openUrl: (url) => invoke("open_url", { url }),
  quit: () => invoke("quit"),
  reportError: (message) => invoke("report_ui_error", { message }),

  discover: () => invoke("discover"),
  importAccounts: (accounts) => invoke("import_accounts", { accounts }),
  addAccount: (kind, label) => invoke("add_account", { kind, label }),
  signIn: (accountId) => invoke("sign_in", { accountId }),
  cancelSignIn: (accountId) => invoke("cancel_sign_in", { accountId }),
  renameAccount: (accountId, label) => invoke("rename_account", { accountId, label }),
  removeAccount: (accountId) => invoke("remove_account", { accountId }),
  updateAccount: (accountId, patch) => invoke("update_account", { accountId, patch }),
  reorderAccounts: (ids) => invoke("reorder_accounts", { ids }),

  updateSettings: (settings) => invoke("update_settings", { settings }),
  completeOnboarding: () => invoke("complete_onboarding"),

  checkForUpdate: () => invoke("check_for_update"),
  installUpdate: () => invoke("install_update"),

  onState: (listener) => subscribe<AppState>("state-changed", listener),
  onLogin: (listener) => subscribe<LoginEvent>("login-event", listener),
  onNavigate: (listener) => subscribe<SettingsSection>("navigate", listener),
};

export const tauriWindowKind = (): WindowKind =>
  getCurrentWindow().label === "settings" ? "settings" : "panel";
