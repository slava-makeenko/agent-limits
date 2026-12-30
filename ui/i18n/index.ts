import { createSignal } from "solid-js";
import type { Language } from "../api";
import { en } from "./en";
import { ru } from "./ru";

const [language, setLanguage] = createSignal<Language>("system");
export { setLanguage };
export type Key = keyof typeof en;

export function locale() {
  const selected = language();
  if (selected !== "system") return selected;
  return globalThis.navigator?.language?.toLowerCase().startsWith("ru") ? "ru" : "en";
}

export function t(key: Key, params: Record<string, string | number> = {}) {
  const dictionary = locale() === "ru" ? ru : en;
  return dictionary[key].replace(/\{(\w+)\}/g, (match, name) => String(params[name] ?? match));
}
