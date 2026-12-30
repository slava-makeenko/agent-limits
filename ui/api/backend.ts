import type {
  AccountPatch,
  AppState,
  Discovery,
  ImportRequest,
  LoginEvent,
  ProviderKind,
  Settings,
  SettingsSection,
  UpdateInfo,
} from "./types";

export type Unsubscribe = () => void;

/** Everything the UI can ask of the core. Commands reject with a readable message. */
export interface Backend {
  getState(): Promise<AppState>;
  /** Re-read limits now; all enabled accounts when no id is given. */
  refresh(accountId?: string): Promise<void>;
  /** The panel became visible: read accounts whose numbers are not fresh. */
  panelOpened(): Promise<void>;
  hidePanel(): Promise<void>;
  /** The panel's content needs this many CSS pixels of height; the window follows. */
  fitPanel(height: number): Promise<void>;
  openSettings(section?: SettingsSection): Promise<void>;
  openUsagePage(kind: ProviderKind): Promise<void>;
  openUrl(url: string): Promise<void>;
  quit(): Promise<void>;
  /** A script error in this window, for the app's log. */
  reportError(message: string): Promise<void>;

  discover(): Promise<Discovery>;
  importAccounts(accounts: ImportRequest[]): Promise<void>;
  /** Creates an account with its own config folder and starts signing it in. Returns its id. */
  addAccount(kind: ProviderKind, label: string | null): Promise<string>;
  signIn(accountId: string): Promise<void>;
  cancelSignIn(accountId: string): Promise<void>;
  renameAccount(accountId: string, label: string | null): Promise<void>;
  /** Stops watching; the CLI's folder and sign-in stay as they are. */
  removeAccount(accountId: string): Promise<void>;
  updateAccount(accountId: string, patch: AccountPatch): Promise<void>;
  reorderAccounts(ids: string[]): Promise<void>;

  updateSettings(settings: Settings): Promise<void>;
  completeOnboarding(): Promise<void>;

  checkForUpdate(): Promise<UpdateInfo | null>;
  installUpdate(): Promise<void>;

  onState(listener: (state: AppState) => void): Promise<Unsubscribe>;
  onLogin(listener: (event: LoginEvent) => void): Promise<Unsubscribe>;
  /** The core asks the settings window to show a section (e.g. "+" in the panel). */
  onNavigate(listener: (section: SettingsSection) => void): Promise<Unsubscribe>;
}

/** The section a settings window was opened on (`?section=`), if any. */
export function initialSection(): SettingsSection | undefined {
  if (typeof location === "undefined") return undefined;
  const section = new URLSearchParams(location.search).get("section");
  return section === "accounts" || section === "general" || section === "about"
    ? section
    : undefined;
}

/** Which window this document renders. */
export type WindowKind = "panel" | "settings";
