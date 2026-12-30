import { For, Show } from "solid-js";
import type { AccountView } from "../../api";
import type { Session } from "../../App";
import { AccountName } from "../../components/AccountName";
import { LoginCard } from "../../components/LoginCard";
import { relativeTime, tooltip } from "../../format";
import { t } from "../../i18n";
import { Glyph, Icon, IconButton } from "../../icons";
import { newest } from "../meters";
import { Meters, StatusNotice, type PanelView } from "../parts";

/** The first look, trimmed: name, then 5 h / 7 d with a thin bar and the countdown. */
export function ClassicLayout(props: PanelView) {
  const { backend, run } = props.session;
  return (
    <>
      <header class="line">
        <h1 class="grow">{t("limits")}</h1>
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
      <div class="panel-body">
        <For
          each={props.accounts().map((a) => a.id)}
          fallback={
            <div class="empty">
              <p>{t("empty")}</p>
              <button onClick={props.add}>{t("setup")}</button>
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

function AccountRow(props: { account: AccountView; now: number; session: Session }) {
  const account = () => props.account;
  return (
    <section class="account" title={tooltip(account(), props.now)}>
      <div class="line account-heading">
        <Glyph kind={account().kind} />
        <AccountName session={props.session} account={account()} />
        <span class="grow" />
        <Show when={account().status === "error"}>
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
      <StatusNotice account={account()} session={props.session}>
        <Meters account={account()} now={props.now} />
      </StatusNotice>
      <LoginCard session={props.session} id={account().id} />
    </section>
  );
}
