import { createEffect, createRenderEffect, createSignal, onCleanup, onMount, Show } from "solid-js";
import type {
  AppState,
  Backend,
  LoginEvent,
  SettingsSection,
  Unsubscribe,
  WindowKind,
} from "./api";
import { initialSection } from "./api/backend";
import { locale, setLanguage, t } from "./i18n";
import { Panel } from "./panel/Panel";
import { SettingsWindow } from "./settings/SettingsWindow";
import { applyTheme } from "./themes";
import { IconButton } from "./icons";

export interface Session {
  backend: Backend;
  state: () => AppState;
  login: (id: string) => LoginEvent | undefined;
  run: (command: Promise<unknown>) => void;
}

export function App(props: { backend: Backend; kind: WindowKind }) {
  const { backend } = props;
  const [state, setState] = createSignal<AppState>();
  const [error, setError] = createSignal("");
  const opened = props.kind === "settings" ? initialSection() : undefined;
  const [navigation, navigate] = createSignal<{ section: SettingsSection } | undefined>(
    opened && { section: opened },
  );
  const [logins, setLogins] = createSignal(new Map<string, LoginEvent>());
  const timers = new Map<string, number>();
  const received = new Map<string, number>();
  /** Accounts some published state has listed: only their disappearance drops a card. */
  const known = new Set<string>();
  const subscriptions: Unsubscribe[] = [];
  let disposed = false;

  function run(command: Promise<unknown>) {
    void command.catch((reason) => setError(String(reason)));
  }

  function progress(event: LoginEvent) {
    const id = event.accountId;
    window.clearTimeout(timers.get(id));
    timers.delete(id);
    received.set(id, Date.now());
    setLogins((prev) => new Map(prev).set(id, event));
    // Success clears itself. A cancel keeps its Retry while the account is signed out
    // (onboarding has no other place for it); the effect below drops it once it isn't.
    if (event.phase === "succeeded") {
      timers.set(
        id,
        window.setTimeout(() => {
          const next = new Map(logins());
          next.delete(id);
          setLogins(next);
          timers.delete(id);
        }, 3150),
      );
    }
  }

  function subscribe(promise: Promise<Unsubscribe>) {
    return promise.then((stop) => {
      if (disposed) stop();
      else subscriptions.push(stop);
    });
  }
  async function load() {
    await Promise.all([
      subscribe(backend.onState(setState)),
      subscribe(backend.onLogin(progress)),
      ...(props.kind === "settings"
        ? [subscribe(backend.onNavigate((section) => navigate({ section })))]
        : []),
    ]);
    const initial = await backend.getState();
    if (!state()) setState(initial);
  }
  onMount(() => run(load()));
  createEffect(() => {
    const accounts = state()?.accounts;
    if (!accounts) return;
    for (const account of accounts) known.add(account.id);
    const current = logins();
    const outdated = [...current].filter(([id, event]) => {
      const account = accounts.find((a) => a.id === id);
      // An account just added signs in before the state that lists it is published.
      if (!account) return known.has(id);
      // Signed in after all (in a terminal, say): a cancel's Retry is no longer needed.
      if (event.phase === "cancelled") return account.status === "ok";
      return (
        event.phase === "failed" &&
        account.status === "ok" &&
        (account.measuredAt ?? 0) > (received.get(id) ?? 0)
      );
    });
    if (!outdated.length) return;
    const next = new Map(current);
    for (const [id] of outdated) {
      next.delete(id);
      received.delete(id);
      window.clearTimeout(timers.get(id));
      timers.delete(id);
    }
    setLogins(next);
  });
  onCleanup(() => {
    disposed = true;
    subscriptions.forEach((stop) => stop());
    timers.forEach((timer) => window.clearTimeout(timer));
  });
  // Before the windows render, so the first layout is already in the right theme.
  createRenderEffect(() => {
    const current = state();
    if (current) applyTheme(current.settings.theme, current.platform);
  });
  createEffect(() => {
    setLanguage(state()?.settings.language ?? "system");
    document.documentElement.lang = locale();
    document.title = props.kind === "panel" ? t("limits") : t("settings") + " · " + t("app");
  });
  const session: Session = { backend, state: () => state()!, login: (id) => logins().get(id), run };
  return (
    <>
      <Show when={state()}>
        {props.kind === "panel" ? (
          <Panel session={session} />
        ) : (
          <SettingsWindow session={session} navigation={navigation()} />
        )}
      </Show>
      <Show when={error()}>
        <div class="notice line" role="alert">
          {error()}
          <IconButton icon="close" label={t("dismiss")} onClick={() => setError("")} />
        </div>
      </Show>
    </>
  );
}
