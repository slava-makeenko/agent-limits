import { createMemo, createSignal, Match, onCleanup, onMount, Switch } from "solid-js";
import type { Session } from "../App";
import { ClassicLayout } from "./layouts/Classic";
import { EncoderLayout } from "./layouts/Encoder";
import { GlassLayout } from "./layouts/Glass";
import type { PanelView } from "./parts";

/**
 * The panel window: opening, Escape, countdown ticks and fitting the window to the content
 * are the same in every theme; what is inside is the theme's layout.
 */
export function Panel(props: { session: Session }) {
  const { state, backend, run } = props.session;
  const accounts = createMemo(() => state().accounts.filter((a) => a.enabled));
  const [now, setNow] = createSignal(Date.now());
  function opened() {
    setNow(Date.now());
    run(backend.panelOpened());
  }
  function hide() {
    run(backend.hidePanel());
  }
  let panelEl!: HTMLElement;
  let fitted = 0;
  /** Asks for the height the content needs, the scrolled part of the list included. */
  function fit() {
    const body = panelEl.querySelector<HTMLElement>(".panel-body");
    const hidden = body ? body.scrollHeight - body.clientHeight : 0;
    const height = Math.ceil(panelEl.offsetHeight + hidden);
    if (height === fitted || height <= 0) return;
    fitted = height;
    run(backend.fitPanel(height));
  }
  function key(event: KeyboardEvent) {
    if (event.key === "Escape" && !event.isComposing) hide();
  }
  onMount(() => {
    opened();
    const timer = setInterval(() => setNow(Date.now()), 30000);
    // Hiding on focus loss is the core's job: it ignores the blur that comes with showing.
    window.addEventListener("focus", opened);
    window.addEventListener("keydown", key);
    const sizes = new ResizeObserver(fit);
    /** Rows come and go, and a theme switch replaces the whole layout. */
    function watch() {
      sizes.observe(panelEl);
      for (const row of panelEl.querySelectorAll(".panel-body > *")) sizes.observe(row);
      fit();
    }
    const changes = new MutationObserver(watch);
    changes.observe(panelEl, { childList: true, subtree: true });
    watch();
    onCleanup(() => {
      clearInterval(timer);
      sizes.disconnect();
      changes.disconnect();
      window.removeEventListener("focus", opened);
      window.removeEventListener("keydown", key);
    });
  });
  const view: PanelView = {
    session: props.session,
    accounts,
    now,
    refreshing: () => accounts().some((a) => a.refreshing),
    add: () => run(backend.openSettings("accounts")),
  };
  const theme = () => state().settings.theme;
  return (
    <main class="panel" ref={panelEl}>
      <Switch>
        <Match when={theme() === "glass"}>
          <GlassLayout {...view} />
        </Match>
        <Match when={theme() === "classic"}>
          <ClassicLayout {...view} />
        </Match>
        <Match when={theme() === "encoder"}>
          <EncoderLayout {...view} />
        </Match>
      </Switch>
    </main>
  );
}
