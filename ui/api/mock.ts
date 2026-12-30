import type { Backend } from "./backend";
import type {
  AccountView,
  AppState,
  LoginEvent,
  Settings,
  SettingsSection,
  Theme,
  WindowView,
} from "./types";
import { fixtures, initialState, sampleAccount, signedOut } from "./fixtures";
import { en } from "../i18n/en";

function summarize(account: AccountView, settings: Settings) {
  let tightest: WindowView | null = null;
  let short: WindowView | null = null;
  for (const window of account.windows) {
    const left = window.remainingPercent;
    window.level =
      left <= settings.criticalThreshold
        ? "critical"
        : left <= settings.warningThreshold
          ? "warning"
          : "normal";
    window.current = window.resetsAt === null || window.resetsAt > Date.now();
    if (!window.current) continue;
    if (!tightest || left < tightest.remainingPercent) tightest = window;
    if (window.minutes < 1440 && (!short || left < short.remainingPercent)) short = window;
  }
  account.headline = settings.headline === "short" ? (short ?? tightest) : tightest;
}

function channel<T>() {
  const listeners = new Set<(value: T) => void>();
  return {
    subscribe: async (listener: (value: T) => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },
    emit: (value: T) => listeners.forEach((listener) => listener(value)),
  };
}

const delay = (ms: number) => new Promise<void>((resolve) => setTimeout(resolve, ms));

export function createMockBackend(scenario: string, theme?: Theme): Backend {
  const state = initialState(scenario);
  if (theme) state.settings.theme = theme;
  const disk = fixtures(state.accounts);
  const states = channel<AppState>();
  const logins = channel<LoginEvent>();
  const navigation = channel<SettingsSection>();
  const pending = new Map<string, () => void>();
  let nextId = 0;
  const update = scenario === "errors" ? { version: "0.2.0", notes: null } : null;

  function snapshot() {
    state.accounts.forEach((account) => summarize(account, state.settings));
    return structuredClone(state);
  }
  const publish = () => states.emit(snapshot());
  function get(id: string) {
    const account = state.accounts.find((a) => a.id === id);
    if (!account) throw new Error("Unknown mock account");
    return account;
  }

  function start(account: AccountView) {
    const accountId = account.id;
    pending.get(accountId)?.();
    const url = setTimeout(
      () => logins.emit({ accountId, phase: "url", url: "https://example.com/login" }),
      400,
    );
    const success = setTimeout(() => {
      pending.delete(accountId);
      account.status = "ok";
      account.errorDetail = null;
      account.stale = false;
      account.measuredAt = Date.now();
      if (!account.windows.length)
        account.windows = sampleAccount(accountId, account.kind, null).windows;
      const found = disk.accounts.find((a) => a.kind === account.kind && a.home === account.home);
      if (found) found.signedIn = true;
      publish();
      logins.emit({ accountId, phase: "succeeded" });
    }, 2000);
    pending.set(accountId, () => {
      clearTimeout(url);
      clearTimeout(success);
      pending.delete(accountId);
    });
    logins.emit({ accountId, phase: "started" });
    publish();
  }

  return {
    getState: async () => snapshot(),
    onState: states.subscribe,
    onLogin: logins.subscribe,
    onNavigate: async (listener) => navigation.subscribe(listener),
    async refresh(id) {
      const targets = state.accounts.filter((a) => !a.refreshing && (id ? a.id === id : a.enabled));
      if (!targets.length) return;
      targets.forEach((a) => (a.refreshing = true));
      publish();
      await delay(800);
      for (const account of targets) {
        account.refreshing = false;
        if (account.status === "ok") {
          account.measuredAt = Date.now();
          account.stale = false;
          for (const window of account.windows) {
            if (window.resetsAt !== null && window.resetsAt <= Date.now()) {
              window.remainingPercent = 100;
              window.resetsAt = Date.now() + window.minutes * 60000;
            }
          }
        }
      }
      publish();
    },
    async panelOpened() {},
    async hidePanel() {},
    async fitPanel() {},
    async openSettings(section) {
      if (
        typeof location !== "undefined" &&
        new URLSearchParams(location.search).get("window") !== "settings"
      ) {
        const params = new URLSearchParams({ window: "settings", mock: scenario });
        if (section) params.set("section", section);
        location.search = params.toString();
      } else if (section) navigation.emit(section);
    },
    async openUsagePage() {},
    async openUrl(url) {
      window.open(url, "_blank", "noopener,noreferrer");
    },
    async quit() {},
    async reportError(message) {
      console.error(message);
    },
    async discover() {
      await delay(600);
      const result = structuredClone(disk);
      for (const found of result.accounts) {
        found.alreadyAdded = state.accounts.some(
          (a) => a.kind === found.kind && a.home === found.home,
        );
      }
      return result;
    },
    async importAccounts(requests) {
      for (const { kind, home, label } of requests) {
        if (state.accounts.some((a) => a.kind === kind && a.home === home)) continue;
        const found = disk.accounts.find((a) => a.kind === kind && a.home === home);
        const account = sampleAccount(String(++nextId), kind, label, home);
        if (found?.email) account.identity = { email: found.email, plan: null, organization: null };
        state.accounts.push(found?.signedIn ? account : signedOut(account));
      }
      publish();
    },
    async addAccount(kind, label) {
      const id = String(++nextId);
      const home = kind === "antigravity" ? null : `/Users/me/.${kind}-accounts/${kind}-${id}`;
      const account = signedOut(sampleAccount(id, kind, label, home));
      if (!disk.accounts.some((a) => a.kind === kind && a.home === home)) {
        disk.accounts.push({
          kind,
          home,
          suggestedLabel: label,
          signedIn: false,
          email: null,
          alreadyAdded: false,
        });
      }
      state.accounts.push(account);
      start(account);
      return id;
    },
    async signIn(id) {
      start(get(id));
    },
    async cancelSignIn(accountId) {
      if (!pending.has(accountId)) return;
      pending.get(accountId)?.();
      logins.emit({ accountId, phase: "cancelled" });
      publish();
    },
    async renameAccount(id, label) {
      const account = get(id);
      account.customLabel = label?.trim() || null;
      account.label = account.customLabel ?? en[account.kind];
      publish();
    },
    async removeAccount(id) {
      pending.get(id)?.();
      state.accounts = state.accounts.filter((a) => a.id !== id);
      publish();
    },
    async updateAccount(id, patch) {
      Object.assign(get(id), patch);
      publish();
    },
    async reorderAccounts(ids) {
      state.accounts = ids.map(get);
      publish();
    },
    async updateSettings(settings) {
      state.settings = structuredClone(settings);
      publish();
    },
    async completeOnboarding() {
      state.settings.onboardingCompleted = true;
      publish();
    },
    async checkForUpdate() {
      return update?.version === state.version ? null : update;
    },
    async installUpdate() {
      if (update) {
        state.version = update.version;
        publish();
      }
    },
  };
}
