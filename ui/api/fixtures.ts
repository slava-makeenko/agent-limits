import type { AccountView, AppState, Discovery, ProviderKind, WindowView } from "./types";
import { en } from "../i18n/en";

const personal = "/Users/me/.codex-accounts/codex-abc123";

export function fixtures(accounts: AccountView[]): Discovery {
  const installed = accounts.some((a) => a.kind === "antigravity" && a.status !== "notInstalled");
  // Keep the fake CLI folders separate from the watch list, even after removal.
  const folders = accounts
    .filter((a) => a.status !== "notInstalled")
    .map((a) => ({
      kind: a.kind,
      home: a.home,
      suggestedLabel: a.customLabel,
      signedIn: a.status !== "signedOut",
      email: a.identity?.email ?? null,
      alreadyAdded: false,
    }));
  return {
    providers: [
      {
        kind: "codex",
        installed: true,
        path: "/Users/me/.local/bin/codex",
        supportsMultipleAccounts: true,
      },
      {
        kind: "claude",
        installed: true,
        path: "/Users/me/.local/bin/claude",
        supportsMultipleAccounts: true,
      },
      {
        kind: "antigravity",
        installed,
        path: installed ? "/Users/me/.local/bin/agy" : null,
        supportsMultipleAccounts: false,
      },
    ],
    accounts: accounts.length
      ? folders
      : [
          {
            kind: "codex",
            home: null,
            suggestedLabel: null,
            signedIn: true,
            email: "dev@example.com",
            alreadyAdded: false,
          },
          {
            kind: "codex",
            home: personal,
            suggestedLabel: "Personal",
            signedIn: false,
            email: null,
            alreadyAdded: false,
          },
          {
            kind: "claude",
            home: null,
            suggestedLabel: null,
            signedIn: true,
            email: "me@example.com",
            alreadyAdded: false,
          },
        ],
  };
}

function meter(
  minutes: number,
  remainingPercent: number,
  until: number | null,
  group: string | null = null,
): WindowView {
  return {
    minutes,
    remainingPercent,
    group,
    resetsAt: until === null ? null : Date.now() + until * 60000 + 30000,
    current: until === null || until > 0,
    level: "normal",
  };
}

export function sampleAccount(
  id: string,
  kind: ProviderKind,
  customLabel: string | null,
  home: string | null = null,
): AccountView {
  return {
    id,
    kind,
    customLabel,
    home,
    label: customLabel || en[kind],
    enabled: true,
    inTray: true,
    status: "ok",
    errorDetail: null,
    refreshing: false,
    stale: false,
    measuredAt: Date.now() - 120000,
    identity: null,
    headline: null,
    windows: [meter(300, 62, 134), meter(10080, 91, 5940)],
  };
}

function defaults(): AccountView[] {
  return [
    {
      ...sampleAccount("work", "codex", "Work Codex"),
      identity: { email: "dev@example.com", plan: "Pro", organization: "Example" },
    },
    {
      ...sampleAccount("personal", "codex", "Personal Codex", personal),
      identity: { email: "someone.long-name@example.com", plan: "Plus", organization: null },
      windows: [meter(300, 24, 44), meter(10080, 73, 3210)],
    },
    {
      ...sampleAccount("claude", "claude", null),
      windows: [meter(300, 86, 209), meter(10080, 68, 4410), meter(10080, 80, 4410, "Opus")],
    },
    {
      ...sampleAccount("agy", "antigravity", null),
      windows: [
        meter(300, 100, null, "Gemini Models"),
        meter(10080, 99, 8160, "Gemini Models"),
        meter(300, 76, 151, "Claude and GPT models"),
        meter(10080, 84, 8160, "Claude and GPT models"),
      ],
    },
    {
      ...sampleAccount("disabled", "claude", "Archive", "/Users/me/.claude-accounts/archive"),
      enabled: false,
    },
  ];
}

export function signedOut(account: AccountView): AccountView {
  return { ...account, status: "signedOut", windows: [], measuredAt: null };
}

function errors(): AccountView[] {
  return [
    signedOut(sampleAccount("out", "codex", null)),
    {
      ...sampleAccount("missing", "antigravity", null),
      status: "notInstalled",
      windows: [],
      measuredAt: null,
    },
    { ...sampleAccount("none", "claude", null), status: "noData", windows: [], measuredAt: null },
    {
      ...sampleAccount("error", "codex", "Work", "/Users/me/.codex-accounts/work"),
      status: "error",
      errorDetail: "CLI timed out after 15 s",
    },
    {
      ...sampleAccount("stale", "claude", "Team", "/Users/me/.claude-accounts/team"),
      stale: true,
      measuredAt: Date.now() - 7200000,
    },
    {
      ...sampleAccount("low", "codex", "Personal", personal),
      windows: [meter(300, 6, 23), meter(10080, 48, 6240)],
    },
    {
      ...sampleAccount("reset", "claude", "Studio", "/Users/me/.claude-accounts/studio"),
      windows: [meter(300, 3, -2), meter(10080, 76, 2880)],
    },
  ];
}

export function initialState(scenario: string): AppState {
  return {
    platform: "macos",
    version: "0.1.0",
    settings: {
      language: "system",
      warningThreshold: 30,
      criticalThreshold: 10,
      notifications: { enabled: true, warning: true, critical: true, restored: true },
      trayMode: "perAccount",
      headline: "tightest",
      theme: "glass",
      launchAtLogin: false,
      onboardingCompleted: scenario !== "onboarding",
    },
    accounts:
      scenario === "errors"
        ? errors()
        : ["empty", "onboarding"].includes(scenario)
          ? []
          : defaults(),
  };
}
