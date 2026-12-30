import { For, Show } from "solid-js";
import type { AccountView, WindowView } from "../../api";
import type { Session } from "../../App";
import { LoginCard } from "../../components/LoginCard";
import { countdown, installHint, period, relativeTime, tooltip } from "../../format";
import { t } from "../../i18n";
import { Glyph, IconButton } from "../../icons";
import { current, headline, newest, pools, tone } from "../meters";
import type { PanelView } from "../parts";

/**
 * The minimal look on the system glass: one row per account with its provider, its name,
 * when its tightest window resets and, on the right, a bar and the share left for each of
 * its windows (5 h over 7 d). Nothing else.
 */
export function GlassLayout(props: PanelView) {
  const { backend, run } = props.session;
  return (
    <>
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
            <Row
              account={props.accounts().find((a) => a.id === id)!}
              now={props.now()}
              session={props.session}
            />
          )}
        </For>
      </div>
      <footer class="line">
        <span class="grow truncate">
          {t("updated", { time: relativeTime(newest(props.accounts()), props.now()) })}
        </span>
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
      </footer>
    </>
  );
}

function Row(props: { account: AccountView; now: number; session: Session }) {
  const account = () => props.account;
  const status = () => account().status;
  const window = () => headline(account(), props.now);
  const { run, backend, login, state } = props.session;
  /** The second line: when the number resets, or why there is no number. */
  const detail = () => {
    const shown = window();
    if (status() === "loading") return t("loading");
    if (status() === "signedOut") return t("signedOut");
    if (status() === "notInstalled") return t("notInstalled");
    if (!account().windows.length) return t(status() === "error" ? "error" : "noData");
    if (!shown) return t("waiting");
    if (shown.resetsAt === null) return "";
    return t("resets", { when: countdown(shown.resetsAt, props.now) });
  };
  /** Bars only for an account that has numbers; the others say why in the second line. */
  const numbers = () =>
    account().windows.length > 0 &&
    status() !== "loading" &&
    status() !== "signedOut" &&
    status() !== "notInstalled" &&
    status() !== "noData";
  const title = () =>
    status() === "notInstalled"
      ? `${tooltip(account(), props.now)}\n${installHint(account().kind, state().platform)}`
      : tooltip(account(), props.now);
  return (
    <section
      class={`row ${account().kind}`}
      classList={{ dim: account().stale || status() === "error" }}
      title={title()}
    >
      <div class="line">
        <Glyph kind={account().kind} />
        <div class="text">
          <div class="name truncate">{account().label}</div>
          <Show when={detail()}>
            <div class="detail truncate">{detail()}</div>
          </Show>
        </div>
        <Show when={numbers()}>
          <div class="bars">
            <For each={bars(account(), props.now)}>
              {(shown) => (
                <Bar
                  account={account()}
                  window={shown}
                  now={props.now}
                  lead={!!detail() && same(shown, window())}
                />
              )}
            </For>
          </div>
        </Show>
        <Show when={status() === "signedOut" && !login(account().id)}>
          <button onClick={() => run(backend.signIn(account().id))}>{t("signIn")}</button>
        </Show>
      </div>
      <LoginCard session={props.session} id={account().id} />
    </section>
  );
}

/** The pool of the account's headline window (or its first pool), short window first. */
function bars(account: AccountView, now: number) {
  const group = (headline(account, now) ?? account.headline)?.group ?? null;
  const groups = pools(account.windows);
  const pool = groups.find(([name]) => name === group) ?? groups[0];
  return [...(pool?.[1] ?? [])].sort((a, b) => a.minutes - b.minutes).slice(0, 2);
}

function same(a: WindowView, b: WindowView | null) {
  return !!b && a.group === b.group && a.minutes === b.minutes;
}

/** `lead`: the window whose reset the second line counts down; its period is set in ink. */
function Bar(props: { account: AccountView; window: WindowView; now: number; lead: boolean }) {
  const valid = () => current(props.window, props.now);
  const percent = () => Math.round(props.window.remainingPercent);
  return (
    <div
      class={`bar ${tone(props.account, props.window, props.now)}`}
      classList={{ lead: props.lead }}
      aria-label={`${period(props.window.minutes)}: ${
        valid() ? t("remaining", { percent: percent() }) : t("waiting")
      }`}
      role="img"
    >
      <span class="period" aria-hidden="true">
        {period(props.window.minutes)}
      </span>
      <span class="track" aria-hidden="true">
        <span style={{ width: valid() ? props.window.remainingPercent + "%" : "0" }} />
      </span>
      <strong aria-hidden="true">{valid() ? percent() + "%" : "—"}</strong>
    </div>
  );
}
