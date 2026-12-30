import { afterEach, expect, it, vi } from "vitest";
import { en } from "./en";
import { ru } from "./ru";
import { setLanguage, t } from "./index";

afterEach(() => {
  vi.unstubAllGlobals();
  setLanguage("system");
});

it("has matching, nonempty translations with the same placeholders", () => {
  expect(Object.keys(en).sort()).toEqual(Object.keys(ru).sort());
  const placeholders = (value: string) => value.match(/\{\w+\}/g)?.sort() ?? [];
  for (const key of Object.keys(en) as (keyof typeof en)[]) {
    expect(en[key].trim()).not.toBe("");
    expect(ru[key].trim()).not.toBe("");
    expect(placeholders(ru[key])).toEqual(placeholders(en[key]));
  }
});

it("follows the system language unless overridden", () => {
  vi.stubGlobal("navigator", { language: "ru-RU" });
  expect(t("limits")).toBe("Лимиты");
  setLanguage("en");
  expect(t("updated", { time: "now" })).toBe("Updated now");
  setLanguage("system");
  vi.stubGlobal("navigator", { language: "fr" });
  expect(t("limits")).toBe("Limits");
});
