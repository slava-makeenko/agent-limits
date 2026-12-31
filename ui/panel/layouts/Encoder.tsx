import { createMemo, For, Match, Show, Switch } from "solid-js";
import type { AccountView } from "../../api";
import type { Session } from "../../App";
import { AccountName } from "../../components/AccountName";
import { Identity } from "../../components/Identity";
import { LoginCard } from "../../components/LoginCard";
import { countdown, period, relativeTime, tooltip } from "../../format";
import { t, type Key } from "../../i18n";
import { Glyph, Icon, IconButton } from "../../icons";
import { Encoder } from "../Encoder";
import { lowest, mark, newest, nextEvent, type Mark } from "../meters";
import { Meters, StatusNotice, type PanelView } from "../parts";

/** The encoder deck: legend bar, next reset, a row of encoders, then the account rows. */
export function EncoderLayout(props: PanelView) {
  const { backend, run } = props.session;
  const next = createMemo(() => nextEvent(props.accounts(), props.now()));
  type Event = NonNullable<ReturnType<typeof nextEvent>>;
  const name = (event: Event) =>
    [event.account.label, event.window.group].filter(Boolean).join(" · ");
  const when = (event: Event) =>
    t("nextReset", {
      period: period(event.window.minutes),
      when: countdown(event.window.resetsAt, props.now()),
    });
  const plated = createMemo(() => lowest(props.accounts(), props.now()));
  return (
    <>
      <header class="legend line">
        <h1 class="grow legend-text">{t("app")}</h1>
        <IconButton icon="add" label={t("add")} onClick={props.add} />
        <IconButton
          icon="refresh"
          label={t("refresh")}
          spinning={props.refreshing()}
          disabled={props.refreshing()}
          onClick={() => run(backend.refresh())}
        />
        <IconButton
          icon="settings"
          label={t("settings")}
          onClick={() => run(backend.openSettings())}
        />
      </header>
      <Show when={next()}>
        {(event) => (
          <p class="next line" title={`${name(event())}: ${when(event())}`}>
            <span class={`lamp ${event().window.level}`} aria-hidden="true" />
            {/* The name gives way; the period and the countdown never do. */}
            <span class="truncate">{name(event())}:</span>
            <span class="when">{when(event())}</span>
          </p>
        )}
      </Show>
      <Show when={props.accounts().length}>
        <div class="encoders" role="group" aria-label={t("encoders")}>
          <For each={props.accounts().map((a) => a.id)}>
            {(id) => (
              <Encoder
                account={props.accounts().find((a) => a.id === id)!}
                now={props.now()}
                plate={plated() === id}
              />
            )}
          </For>
        </div>
      </Show>
      <div class="panel-body">
        <For
          each={props.accounts().map((a) => a.id)}
          fallback={
            <div class="empty">
              <p>{t("empty")}</p>
              <button class="primary" onClick={props.add}>
                {t("setup")}
              </button>
            </div>
          }
        >
          {(id) => (
            <AccountRow
              account={props.accounts().find((a) => a.id === id)!}
              now={props.now()}
              session={props.session}
            />
          )}
        </For>
      </div>
      <footer class="line">
        <span class="grow">
          {t("updated", { time: relativeTime(newest(props.accounts()), props.now()) })}
        </span>
        <button class="plain" onClick={() => run(backend.quit())}>
          {t("quit")}
        </button>
      </footer>
    </>
  );
}

const MARK_LABEL: Record<Mark, Key> = {
  fine: "markFine",
  warning: "markWarning",
  critical: "markCritical",
  stale: "markStale",
  error: "error",
  busy: "markBusy",
  off: "noData",
};

/** The fixed state cell: an unlit LED when fine; states mark in place, rows never vanish. */
function StateCell(props: { account: AccountView; now: number }) {
  const state = () => mark(props.account, props.now);
  const label = () =>
    state() === "error" ? (props.account.errorDetail ?? t("error")) : t(MARK_LABEL[state()]);
  return (
    <Show when={state() !== "off"}>
      <span class={`cell ${state()}`} role="img" aria-label={label()} title={label()}>
        <Switch>
          <Match when={state() === "busy"}>
            <Icon name="spinner" />
          </Match>
          <Match when={["warning", "critical", "error"].includes(state())}>
            <svg viewBox="0 0 10 10" aria-hidden="true">
              <path d="M5 2v3.6M5 7.6v.2" />
            </svg>
          </Match>
        </Switch>
      </span>
    </Show>
  );
}

function AccountRow(props: { account: AccountView; now: number; session: Session }) {
  const account = () => props.account;
  return (
    <section class={`account ${account().kind}`} title={tooltip(account(), props.now)}>
      <div class="line account-heading">
        <Glyph kind={account().kind} />
        <AccountName session={props.session} account={account()} />
        <Identity info={account().identity} />
        <StateCell account={account()} now={props.now} />
      </div>
      <StatusNotice account={account()} session={props.session}>
        <Meters account={account()} now={props.now} scale />
      </StatusNotice>
      <LoginCard session={props.session} id={account().id} />
    </section>
  );
}
