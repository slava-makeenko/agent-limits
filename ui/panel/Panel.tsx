import { createMemo, createSignal, For, Match, onCleanup, onMount, Show, Switch } from "solid-js";
import type { AccountView, WindowView } from "../api";
import type { Session } from "../App";
import { AccountName } from "../components/AccountName";
import { LoginCard } from "../components/LoginCard";
import { countdown, identity, installHint, period, relativeTime, tooltip } from "../format";
import { t } from "../i18n";
import { Glyph, Icon, IconButton } from "../icons";
import { current, newest, pools, tone } from "./meters";

export function Panel(props: { session: Session }) {
  const { state, backend, run } = props.session;
  const accounts = createMemo(() => state().accounts.filter((a) => a.enabled));
  const refreshing = () => accounts().some((a) => a.refreshing);
  const [now, setNow] = createSignal(Date.now());
  function opened() {
    setNow(Date.now());
    run(backend.panelOpened());
  }
  function hide() {
    run(backend.hidePanel());
  }
  let panelEl!: HTMLElement;
  let bodyEl!: HTMLDivElement;
  let fitted = 0;
  /** Asks for the height the content needs, scrolled part included. */
  function fit() {
    const height = Math.ceil(panelEl.offsetHeight - bodyEl.clientHeight + bodyEl.scrollHeight);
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
    const observer = new ResizeObserver(fit);
    observer.observe(panelEl);
    for (const child of bodyEl.children) observer.observe(child);
    const rows = new MutationObserver(() => {
      for (const child of bodyEl.children) observer.observe(child);
      fit();
    });
    rows.observe(bodyEl, { childList: true });
    onCleanup(() => {
      clearInterval(timer);
      observer.disconnect();
      rows.disconnect();
      window.removeEventListener("focus", opened);
      window.removeEventListener("keydown", key);
    });
  });
  const add = () => run(backend.openSettings("accounts"));
  return (
    <main class="panel" ref={panelEl}>
      <header class="line">
        <h1 class="grow">{t("limits")}</h1>
        <IconButton icon="add" label={t("add")} onClick={add} />
        <IconButton
          icon="refresh"
          label={t("refresh")}
          spinning={refreshing()}
          disabled={refreshing()}
          onClick={() => run(backend.refresh())}
        />
        <IconButton
          icon="settings"
          label={t("settings")}
          onClick={() => run(backend.openSettings())}
        />
      </header>
      <div class="panel-body" ref={bodyEl}>
        <For
          each={accounts().map((a) => a.id)}
          fallback={
            <div class="empty">
              <p>{t("empty")}</p>
              <button onClick={add}>{t("setup")}</button>
            </div>
          }
        >
          {(id) => (
            <AccountRow
              account={accounts().find((a) => a.id === id)!}
              now={now()}
              session={props.session}
            />
          )}
        </For>
      </div>
      <footer class="line">
        <span class="grow">{t("updated", { time: relativeTime(newest(accounts()), now()) })}</span>
        <button class="plain" onClick={() => run(backend.quit())}>
          {t("quit")}
        </button>
      </footer>
    </main>
  );
}

function AccountRow(props: { account: AccountView; now: number; session: Session }) {
  const account = () => props.account;
  const status = () => account().status;
  const { run, backend, login, state } = props.session;
  return (
    <section class="account" title={tooltip(account(), props.now)}>
      <div class="line account-heading">
        <Glyph kind={account().kind} />
        <AccountName session={props.session} account={account()} />
        <span class="identity truncate">{identity(account().identity)}</span>
        <Show when={status() === "error"}>
          <span
            class="warning"
            title={account().errorDetail ?? t("error")}
            role="img"
            aria-label={t("error")}
          >
            <Icon name="warning" />
          </span>
        </Show>
        <Show when={account().refreshing}>
          <Icon name="spinner" />
        </Show>
      </div>
      <Switch fallback={<Meters account={account()} now={props.now} />}>
        <Match when={status() === "loading"}>
          <div class="meters skeleton" role="status" aria-label={t("loading")}>
            <span />
            <span />
          </div>
        </Match>
        <Match when={status() === "signedOut"}>
          <Show when={!login(account().id)}>
            <div class="line muted">
              <span class="grow">{t("signedOut")}</span>
              <button onClick={() => run(backend.signIn(account().id))}>{t("signIn")}</button>
            </div>
          </Show>
        </Match>
        <Match when={status() === "notInstalled"}>
          <div class="muted">
            {t("notInstalled")} · <code>{installHint(account().kind, state().platform)}</code>
          </div>
        </Match>
        <Match when={status() === "noData" || !account().windows.length}>
          <span class="muted">{t(status() === "error" ? "error" : "noData")}</span>
        </Match>
      </Switch>
      <LoginCard session={props.session} id={account().id} />
    </section>
  );
}

function Meters(props: { account: AccountView; now: number }) {
  const groups = createMemo(() => pools(props.account.windows));
  return (
    <For each={groups()}>
      {([group, windows]) => (
        <div class="pool">
          <Show when={group !== null}>
            <div class="group truncate">{group}</div>
          </Show>
          <div class="meters">
            <For each={windows}>
              {(window) => <Meter account={props.account} window={window} now={props.now} />}
            </For>
          </div>
        </div>
      )}
    </For>
  );
}

function Meter(props: { account: AccountView; window: WindowView; now: number }) {
  const window = props.window;
  const valid = () => current(window, props.now);
  const percent = Math.round(window.remainingPercent);
  return (
    <div class={tone(props.account, window, props.now)}>
      <div class="line">
        <span class="grow period">{period(window.minutes)}</span>
        <strong aria-label={valid() ? t("remaining", { percent }) : undefined}>
          {valid() ? percent + "%" : "—"}
        </strong>
      </div>
      <div class="track">
        <div style={{ width: valid() ? window.remainingPercent + "%" : "0" }} />
      </div>
      <div class="countdown">{valid() ? countdown(window.resetsAt, props.now) : t("waiting")}</div>
    </div>
  );
}
