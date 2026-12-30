import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { createMockBackend } from "./mock";
import type { AppState, LoginEvent } from "./types";
import { importSelection } from "../settings/accountActions";

beforeEach(() => {
  vi.useFakeTimers();
});
afterEach(() => {
  vi.useRealTimers();
});

it("notifies at refresh start and finish, skips disabled accounts, and unsubscribes", async () => {
  const backend = createMockBackend("default");
  const snapshots: AppState[] = [];
  const stop = await backend.onState((state) => snapshots.push(state));
  const refresh = backend.refresh();
  expect(snapshots[0]?.accounts.map((a) => a.refreshing)).toEqual([true, true, true, true, false]);
  await vi.advanceTimersByTimeAsync(800);
  await refresh;
  expect(snapshots[1]?.accounts.some((a) => a.refreshing)).toBe(false);
  expect(snapshots[0]?.accounts[0]?.refreshing).toBe(true);
  expect(snapshots[1]?.accounts[0]?.measuredAt).toBe(Date.now());
  stop();
  await backend.renameAccount("work", null);
  expect(snapshots).toHaveLength(2);
});

it("recomputes levels and headline from the full settings object", async () => {
  const backend = createMockBackend("default");
  const { accounts, settings } = await backend.getState();
  expect(accounts[1]?.headline?.level).toBe("warning");
  expect(accounts[2]?.headline?.remainingPercent).toBe(68);
  await backend.updateSettings({
    ...settings,
    headline: "short",
    criticalThreshold: 24,
    warningThreshold: 62,
  });
  const updated = (await backend.getState()).accounts;
  expect(updated[1]?.headline?.level).toBe("critical");
  expect(updated[0]?.windows.map((w) => w.level)).toEqual(["warning", "normal"]);
  expect(updated[2]?.headline?.remainingPercent).toBe(86);
});

it("excludes elapsed windows from both headline rules", async () => {
  const backend = createMockBackend("errors");
  const { accounts, settings } = await backend.getState();
  expect(accounts.at(-1)?.headline?.minutes).toBe(10080);
  await backend.updateSettings({ ...settings, headline: "short" });
  expect((await backend.getState()).accounts.at(-1)?.headline?.minutes).toBe(10080);
});

it("cancels a pending login without a late success and supports retry", async () => {
  const backend = createMockBackend("empty");
  const events: LoginEvent[] = [];
  await backend.onLogin((event) => events.push(event));
  const id = await backend.addAccount("claude", null);
  await vi.advanceTimersByTimeAsync(500);
  expect(events[1]).toEqual({ accountId: id, phase: "url", url: "https://example.com/login" });
  await backend.cancelSignIn(id);
  await vi.advanceTimersByTimeAsync(2000);
  expect(events.map((e) => e.phase)).toEqual(["started", "url", "cancelled"]);
  await backend.signIn(id);
  await vi.advanceTimersByTimeAsync(2000);
  expect(events.at(-1)?.phase).toBe("succeeded");
  expect((await backend.getState()).accounts[0]?.status).toBe("ok");
});

it("imports discovered accounts before adding new ones and only signs in where needed", async () => {
  const backend = createMockBackend("onboarding");
  const scan = backend.discover();
  await vi.advanceTimersByTimeAsync(600);
  const { accounts } = await scan;
  const ids = await importSelection(
    backend,
    accounts.map((row) => ({ ...row, checked: true, label: row.suggestedLabel ?? "" })),
    [{ kind: "claude", label: "Team" }],
    (promise) => void promise,
  );
  const imported = (await backend.getState()).accounts;
  expect(imported.map((a) => a.label)).toEqual(["Codex", "Personal", "Claude", "Team"]);
  expect(ids.sort()).toEqual(imported.filter((a) => a.status === "signedOut").map((a) => a.id));
  await vi.advanceTimersByTimeAsync(2000);
  expect((await backend.getState()).accounts.every((a) => a.status === "ok")).toBe(true);
});

it("keeps the CLI sign-in when an account is removed and rediscovered", async () => {
  const backend = createMockBackend("default");
  await backend.removeAccount("personal");
  const scan = backend.discover();
  await vi.advanceTimersByTimeAsync(600);
  const { accounts } = await scan;
  const found = accounts.filter((a) => !a.alreadyAdded);
  expect(found).toMatchObject([{ suggestedLabel: "Personal Codex", signedIn: true }]);
});

it("takes each new account out of the form once created, so a retry adds only the rest", async () => {
  const backend = createMockBackend("onboarding");
  const extras = [
    { kind: "codex" as const, label: "One" },
    { kind: "codex" as const, label: "Two" },
  ];
  const created: string[] = [];
  const add = backend.addAccount.bind(backend);
  let calls = 0;
  backend.addAccount = async (kind, label) => {
    calls += 1;
    if (calls === 2) throw new Error("disk full");
    return add(kind, label);
  };
  await expect(
    importSelection(backend, [], extras, (p) => void p, (extra) => created.push(extra.label)),
  ).rejects.toThrow("disk full");
  expect(created).toEqual(["One"]);
});
