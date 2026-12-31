import { createMemo, Index, Match, Show, Switch, type JSX } from "solid-js";
import type { AccountView, WindowView } from "../api";
import type { Session } from "../App";
import { countdown, installHint, period } from "../format";
import { t } from "../i18n";
import { current, pools, tone } from "./meters";

/** What every layout gets from the panel shell. */
export interface PanelView {
  session: Session;
  /** Enabled accounts, in order. */
  accounts: () => AccountView[];
  /** Re-read every 30 s and on each opening, for countdowns. */
  now: () => number;
  refreshing: () => boolean;
  /** Opens settings on the add form. */
  add: () => void;
}

/** Antigravity has no one-line install command: its own site is the hint. */
export const ANTIGRAVITY_SITE = "https://antigravity.google";

/**
 * An account with no numbers to show says why (loading, signed out, CLI missing, no data);
 * otherwise `children`, the layout's own numbers.
 */
export function StatusNotice(props: {
  account: AccountView;
  session: Session;
  children: JSX.Element;
}) {
  const account = () => props.account;
  const status = () => account().status;
  const { run, backend, login, state } = props.session;
  return (
    <Switch fallback={props.children}>
      <Match when={status() === "loading"}>
        <div class="meters skeleton" role="status" aria-label={t("loading")}>
          <span />
          <span />
        </div>
      </Match>
      <Match when={status() === "signedOut"}>
        <Show when={!login(account().id)}>
          <div class="line notice-row muted">
            <span class="grow">{t("signedOut")}</span>
            <button onClick={() => run(backend.signIn(account().id))}>{t("signIn")}</button>
          </div>
        </Show>
      </Match>
      <Match when={status() === "notInstalled"}>
        <div class="notice-row muted">
          {t("notInstalled")} ·{" "}
          <Show
            when={account().kind === "antigravity"}
            fallback={<code>{installHint(account().kind, state().platform)}</code>}
          >
            <button class="link" onClick={() => run(backend.openUrl(ANTIGRAVITY_SITE))}>
              {installHint(account().kind, state().platform)}
            </button>
          </Show>
        </div>
      </Match>
      <Match when={status() === "noData" || !account().windows.length}>
        <div class="notice-row muted">{t(status() === "error" ? "error" : "noData")}</div>
      </Match>
    </Switch>
  );
}

/** The 5 h / 7 d meters of each pool; `scale` adds the printed quartile scale. */
export function Meters(props: { account: AccountView; now: number; scale?: boolean }) {
  const groups = createMemo(() => pools(props.account.windows));
  // Index, not For: the state is rebuilt on every update, and keeping each meter's element
  // by position is what lets its bar sweep to the new value.
  return (
    <Index each={groups()}>
      {(pool) => (
        <div class="pool">
          <Show when={pool()[0] !== null}>
            <div class="group truncate">{pool()[0]}</div>
          </Show>
          <div class="meters">
            <Index each={pool()[1]}>
              {(window) => (
                <Meter
                  account={props.account}
                  window={window()}
                  now={props.now}
                  scale={props.scale}
                />
              )}
            </Index>
          </div>
        </div>
      )}
    </Index>
  );
}

function Meter(props: { account: AccountView; window: WindowView; now: number; scale?: boolean }) {
  const window = () => props.window;
  const valid = () => current(window(), props.now);
  const percent = () => Math.round(window().remainingPercent);
  return (
    <div class={`meter ${tone(props.account, window(), props.now)}`}>
      <div class="line">
        <span class="grow period">{period(window().minutes)}</span>
        <strong aria-label={valid() ? t("remaining", { percent: percent() }) : undefined}>
          {valid() ? percent() + "%" : "—"}
        </strong>
      </div>
      <div class="track" aria-hidden="true">
        <div style={{ width: valid() ? window().remainingPercent + "%" : "0" }} />
      </div>
      <Show when={props.scale}>
        <div class="scale" aria-hidden="true" />
      </Show>
      <div class="countdown">
        {valid() ? countdown(window().resetsAt, props.now) : t("waiting")}
      </div>
    </div>
  );
}
