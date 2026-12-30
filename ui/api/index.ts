import type { Backend, WindowKind } from "./backend";

export type * from "./types";
export type { Backend, Unsubscribe, WindowKind } from "./backend";

const inTauri = () => "__TAURI_INTERNALS__" in window;

/**
 * The real core inside the app; an in-memory stand-in in a plain browser (`npm run dev`),
 * so every screen can be built and checked without Rust. Pick the window with
 * `?window=panel` or `?window=settings`, the mock scenario with `&mock=<name>`.
 */
export async function connect(): Promise<{ backend: Backend; window: WindowKind }> {
  if (inTauri()) {
    const { tauriBackend, tauriWindowKind } = await import("./tauri");
    return { backend: tauriBackend, window: tauriWindowKind() };
  }
  const { createMockBackend } = await import("./mock");
  const params = new URLSearchParams(location.search);
  const kind = params.get("window") === "settings" ? "settings" : "panel";
  return { backend: createMockBackend(params.get("mock") ?? "default"), window: kind };
}
