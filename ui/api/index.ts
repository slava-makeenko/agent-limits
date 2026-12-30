import type { Backend, WindowKind } from "./backend";
import type { Theme } from "./types";

export type * from "./types";
export type { Backend, Unsubscribe, WindowKind } from "./backend";

const inTauri = () => "__TAURI_INTERNALS__" in window;

/**
 * The real core inside the app; an in-memory stand-in in a plain browser (`npm run dev`),
 * so every screen can be built and checked without Rust. Pick the window with
 * `?window=panel` or `?window=settings`, the mock scenario with `&mock=<name>`, the theme with
 * `&theme=glass|classic|encoder`.
 */
export async function connect(): Promise<{ backend: Backend; window: WindowKind }> {
  if (inTauri()) {
    const { tauriBackend, tauriWindowKind } = await import("./tauri");
    return { backend: tauriBackend, window: tauriWindowKind() };
  }
  const { createMockBackend } = await import("./mock");
  const params = new URLSearchParams(location.search);
  const kind = params.get("window") === "settings" ? "settings" : "panel";
  const theme = params.get("theme");
  const themes: Theme[] = ["glass", "classic", "encoder"];
  return {
    backend: createMockBackend(
      params.get("mock") ?? "default",
      themes.find((name) => name === theme),
    ),
    window: kind,
  };
}
