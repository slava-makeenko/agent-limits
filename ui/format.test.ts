import { afterEach, expect, it } from "vitest";
import { countdown, installHint, period, relativeTime } from "./format";
import { setLanguage } from "./i18n";

const minute = 60000;
const now = Date.UTC(2026, 0, 1);
afterEach(() => {
  setLanguage("system");
});

it.each([
  [30, "0.5 h", "0,5 ч"],
  [300, "5 h", "5 ч"],
  [10080, "7 d", "7 д"],
  [60, "1 h", "1 ч"],
  [1440, "1 d", "1 д"],
  [720, "12 h", "12 ч"],
] as const)("labels a %i minute window", (minutes, en, ru) => {
  setLanguage("en");
  expect(period(minutes)).toBe(en);
  setLanguage("ru");
  expect(period(minutes)).toBe(ru);
});

it.each([
  [null, "—", "—"],
  [-1, "Waiting for update", "Ожидание обновления"],
  [0, "Waiting for update", "Ожидание обновления"],
  [0.1, "in 1 min", "через 1 мин"],
  [14, "in 14 min", "через 14 мин"],
  [59, "in 59 min", "через 59 мин"],
  [60, "in 1 h 0 m", "через 1 ч 0 мин"],
  [134, "in 2 h 14 m", "через 2 ч 14 мин"],
  [1439, "in 23 h 59 m", "через 23 ч 59 мин"],
  [1440, "in 1 d 0 h", "через 1 д 0 ч"],
  [5940, "in 4 d 3 h", "через 4 д 3 ч"],
] as const)("formats a reset %s minutes away", (minutes, en, ru) => {
  const reset = minutes === null ? null : now + minutes * minute;
  setLanguage("en");
  expect(countdown(reset, now)).toBe(en);
  setLanguage("ru");
  expect(countdown(reset, now)).toBe(ru);
});

it.each([
  [null, "—", "—"],
  [-1, "just now", "только что"],
  [0, "just now", "только что"],
  [2, "2 min ago", "2 мин назад"],
  [119, "1 h ago", "1 ч назад"],
  [2880, "2 d ago", "2 д назад"],
] as const)("formats a measurement %s minutes old", (minutes, en, ru) => {
  const time = minutes === null ? null : now - minutes * minute;
  setLanguage("en");
  expect(relativeTime(time, now)).toBe(en);
  setLanguage("ru");
  expect(relativeTime(time, now)).toBe(ru);
});

it("suggests the installer for the person's system", () => {
  setLanguage("en");
  expect(installHint("claude", "windows")).toContain("install.ps1");
  expect(installHint("claude", "macos")).toContain("install.sh");
  expect(installHint("codex", "windows")).toBe("npm i -g @openai/codex");
});
