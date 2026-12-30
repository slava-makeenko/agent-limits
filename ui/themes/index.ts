import type { Platform, Theme } from "../api";
import classic from "./classic/index.css?inline";
import encoder from "./encoder/index.css?inline";
import glass from "./glass/index.css?inline";

/**
 * Each theme is one complete stylesheet (tokens, base, panel, settings), so no theme's rules
 * can leak into another: switching swaps the sheet instead of scoping every selector.
 */
const SHEETS: Record<Theme, string> = { glass, classic, encoder };

/** Puts `theme`'s sheet in place and tells the page which theme and platform it is on. */
export function applyTheme(theme: Theme, platform: Platform) {
  let style = document.getElementById("theme") as HTMLStyleElement | null;
  if (!style) {
    style = document.createElement("style");
    style.id = "theme";
    document.head.append(style);
  }
  if (style.dataset.theme !== theme) {
    style.textContent = SHEETS[theme];
    style.dataset.theme = theme;
  }
  const root = document.documentElement;
  root.dataset.theme = theme;
  root.dataset.platform = platform;
}
