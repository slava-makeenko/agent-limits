import { createMemo, createSignal, For, Index, onCleanup, Show } from "solid-js";
import type { AccountView, WindowView } from "../../api";
import type { Session } from "../../App";
import { LoginCard } from "../../components/LoginCard";
import { countdown, installHint, period, relativeTime, tooltip } from "../../format";
import { t } from "../../i18n";
import { Glyph, IconButton } from "../../icons";
import { current, headline, newest, pools, tone as toneOf } from "../meters";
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
  const windows = createMemo(() => bars(account(), props.now));
  /** The bars under the pointer and under the keyboard focus, by window key. */
  const [hovered, setHovered] = createSignal<string | null>(null);
  const [focused, setFocused] = createSignal<string | null>(null);
  // The panel hides on blur, often with the pointer still on a bar: no mouseleave comes.
  const forget = () => {
    setHovered(null);
    setFocused(null);
  };
  globalThis.addEventListener("blur", forget);
  onCleanup(() => globalThis.removeEventListener("blur", forget));
  /**
   * The window the second line is about: the hovered bar, else the focused one, if it has a
   * line of its own to show (a reset or "waiting").
   */
  const target = () => {
    const aimed = hovered() ?? focused();
    const window = windows().find((w) => key(w) === aimed);
    return window && resetLine(window, props.now) ? window : null;
  };
  /** The pool's name when the bars show a named pool: a model group, a scoped limit. */
  const group = () => shortGroup(windows()[0]?.group ?? null);
  /** The second line: a reset countdown, or why there is no number. */
  const detail = () => {
    const shown = window();
    if (status() === "loading") return t("loading");
    if (status() === "signedOut") return t("signedOut");
    if (status() === "notInstalled") return t("notInstalled");
    if (status() === "noData" || !account().windows.length) {
      return t(status() === "error" ? "error" : "noData");
    }
    const aimed = target();
    if (aimed) return resetLine(aimed, props.now);
    // The last reading stays on the bars, dimmed; the line says why it is not fresh (the
    // full reason is in the tooltip).
    if (status() === "error") return t("errorShort");
    if (!shown) return t("waiting");
    return resetLine(shown, props.now);
  };
  /** Bars only for an account that has numbers; the others say why in the second line. */
  const numbers = () =>
    account().windows.length > 0 &&
    status() !== "loading" &&
    status() !== "signedOut" &&
    status() !== "notInstalled" &&
    status() !== "noData";
  /** The window the second line counts down: the pointed one, else the headline, when the
   *  line is its countdown (not an error or a status). */
  const lead = () => {
    const aimed = target();
    if (aimed) return aimed;
    const shown = window();
    return shown && detail() && detail() === resetLine(shown, props.now) ? shown : null;
  };
  const title = () =>
    [
      tooltip(account(), props.now),
      numbers() && windows()[0]?.group,
      status() === "notInstalled" && installHint(account().kind, state().platform),
    ]
      .filter(Boolean)
      .join("\n");
  return (
    // One class string: Solid's classList and a changing class attribute overwrite each other.
    <section
      class={`row ${account().kind}${account().stale || status() === "error" ? " dim" : ""}`}
    >
      <div class="line">
        {/* The row's tooltip stays off the bars, where it would cover what they reveal. */}
        <div class="who" title={title()}>
          <Glyph kind={account().kind} />
          <div class="text">
            <div class="name truncate">
              {account().label}
              <Show when={numbers() && group()}>
                <span class="group"> · {group()}</span>
              </Show>
            </div>
            <Show when={detail()}>
              <div class="detail truncate">{detail()}</div>
            </Show>
          </div>
        </div>
        <Show when={numbers()}>
          <div class="bars" onMouseLeave={() => setHovered(null)}>
            {/* Index, not For: the state is rebuilt on every update, and keeping each bar's
                element is what lets its fill sweep to the new value. */}
            <Index each={windows()}>
              {(shown) => (
                <Bar
                  account={account()}
                  window={shown()}
                  now={props.now}
                  lead={same(shown(), lead())}
                  name={[account().label, group()].filter(Boolean).join(" · ")}
                  hover={() => setHovered(key(shown()))}
                  focus={(on) => setFocused(on ? key(shown()) : null)}
                />
              )}
            </Index>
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

/** "resets in 2 h 14 m" for a window, "waiting" once it has reset, "" with no reset time. */
function resetLine(window: WindowView, now: number) {
  if (!current(window, now)) return t("waiting");
  if (window.resetsAt === null) return "";
  return t("resets", { when: countdown(window.resetsAt, now) });
}

/** The pool of the account's headline window (or its first pool), short window first. */
function bars(account: AccountView, now: number) {
  const group = (headline(account, now) ?? account.headline)?.group ?? null;
  const groups = pools(account.windows);
  const pool = groups.find(([name]) => name === group) ?? groups[0];
  return [...(pool?.[1] ?? [])].sort((a, b) => a.minutes - b.minutes).slice(0, 2);
}

/** "Gemini Models" → "Gemini": the pool's own name without the generic word. */
function shortGroup(group: string | null) {
  return group?.replace(/\s+models?$/i, "").trim() || group;
}

function key(window: WindowView) {
  return `${window.group ?? ""}:${window.minutes}`;
}

function same(a: WindowView, b: WindowView | null) {
  return !!b && key(a) === key(b);
}

/**
 * One window as a meter. `lead`: the window whose reset the second line counts down; its
 * period is set in ink. Hovering or focusing the bar makes it the lead. `name` is the
 * account (and pool) the meter belongs to, for screen readers.
 */
function Bar(props: {
  account: AccountView;
  window: WindowView;
  now: number;
  lead: boolean;
  name: string;
  hover: () => void;
  focus: (on: boolean) => void;
}) {
  const valid = () => current(props.window, props.now);
  const percent = () => Math.round(props.window.remainingPercent);
  const reset = () => resetLine(props.window, props.now);
  const tone = () => toneOf(props.account, props.window, props.now);
  return (
    <div
      class={`bar ${tone()}${props.lead ? " lead" : ""}`}
      role="meter"
      tabindex="0"
      aria-label={`${props.name}, ${period(props.window.minutes)}`}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={valid() ? percent() : 0}
      aria-valuetext={
        valid()
          ? [t("remaining", { percent: percent() }), reset()].filter(Boolean).join(", ")
          : t("waiting")
      }
      onMouseEnter={() => props.hover()}
      // Keyboard focus only: a click also focuses the bar, and the line would then stay on
      // it after the pointer left.
      onFocus={(event) => props.focus(event.currentTarget.matches(":focus-visible"))}
      onBlur={() => props.focus(false)}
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
