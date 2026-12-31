import { expect, it } from "vitest";
import { initialState } from "../api/fixtures";
import { current, lowest, mark, newest, nextEvent, pools, tone } from "./meters";

it("keeps the main pool first and the provider's group order", () => {
  const { accounts } = initialState("default");
  const grouped = accounts[3]!.windows;
  const main = accounts[0]!.windows;
  expect(pools([...grouped, ...main])).toEqual([
    [null, main],
    ["Gemini Models", grouped.slice(0, 2)],
    ["Claude and GPT models", grouped.slice(2)],
  ]);
});

it("dims stale and failed reads and expires a window between refreshes", () => {
  const account = initialState("default").accounts[0]!;
  const window = { ...account.windows[0]!, resetsAt: 90 };
  expect(tone(account, window, 89)).toBe("codex");
  expect(tone({ ...account, stale: true }, window, 89)).toBe("dim");
  expect(tone({ ...account, status: "error" }, window, 89)).toBe("dim");
  expect(tone(account, { ...window, level: "critical" }, 89)).toBe("critical");
  expect(tone(account, window, 90)).toBe("dim");
  expect(current({ ...window, current: false }, 89)).toBe(false);
  expect(current({ ...window, resetsAt: null }, 91)).toBe(true);
});

it("uses the newest actual measurement and handles empty accounts", () => {
  const account = initialState("default").accounts[0]!;
  expect(newest([])).toBeNull();
  expect(newest([3, null, 1].map((measuredAt) => ({ ...account, measuredAt })))).toBe(3);
});

it("marks each row by its worst current window, its read or its state", () => {
  const account = initialState("default").accounts[0]!;
  const low = (level: "warning" | "critical") =>
    account.windows.map((w, i) => (i === 1 ? { ...w, level } : w));
  const at = 0;
  expect(mark({ ...account, windows: account.windows.map((w) => ({ ...w, level: "normal" as const })) }, at)).toBe("fine");
  expect(mark({ ...account, windows: low("warning") }, at)).toBe("warning");
  expect(mark({ ...account, windows: low("critical") }, at)).toBe("critical");
  expect(mark({ ...account, stale: true }, at)).toBe("stale");
  expect(mark({ ...account, status: "error" }, at)).toBe("error");
  expect(mark({ ...account, status: "signedOut" }, at)).toBe("off");
  expect(mark({ ...account, refreshing: true }, at)).toBe("busy");
});

it("names the soonest reset of a low window first, else the soonest reset", () => {
  const [a, b] = initialState("default").accounts;
  const w = (resetsAt: number, level: "normal" | "warning" = "normal") => ({
    group: null,
    minutes: 300,
    remainingPercent: 50,
    resetsAt,
    current: true,
    level,
  });
  const one = { ...a!, status: "ok" as const, stale: false, windows: [w(100), w(500, "warning")] };
  const two = { ...b!, status: "ok" as const, stale: false, windows: [w(50)] };
  expect(nextEvent([one, two], 0)?.window.resetsAt).toBe(500);
  const calm = { ...one, windows: [w(100)] };
  expect(nextEvent([calm, two], 0)?.account.id).toBe(two.id);
  expect(nextEvent([{ ...two, stale: true }], 0)).toBeNull();
});

it("puts the plate on the single lowest number, never on a tie", () => {
  const accounts = initialState("default").accounts.filter((a) => a.windows.length);
  const at = (percent: number, account: (typeof accounts)[number]) => {
    const window = { ...account.windows[0]!, remainingPercent: percent, resetsAt: null };
    return { ...account, windows: [window], headline: window };
  };
  const [x, y, z] = accounts;
  expect(lowest([at(40, x!), at(20, y!)], 0)).toBe(y!.id);
  expect(lowest([at(50, x!), at(50, y!)], 0)).toBeNull();
  expect(lowest([at(50, x!)], 0)).toBeNull();
  // A tie at the bottom, by the numbers on screen.
  expect(lowest([at(20, x!), at(20.4, y!), at(80, z!)], 0)).toBeNull();
  // A stale reading never takes the plate.
  expect(lowest([{ ...at(10, x!), stale: true }, at(30, y!), at(80, z!)], 0)).toBe(y!.id);
});
