import { expect, it } from "vitest";
import { initialState } from "../api/fixtures";
import { current, newest, pools, tone } from "./meters";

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
