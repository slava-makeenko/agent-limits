import { createEffect, createSignal, For, onCleanup, Show } from "solid-js";
import type { AccountView, ProviderKind } from "../api";
import type { Session } from "../App";
import { AccountName } from "../components/AccountName";
import { LoginCard } from "../components/LoginCard";
import { Identity } from "../components/Identity";
import { t } from "../i18n";
import { Glyph, Icon, IconButton } from "../icons";
import { move, providers, signedIn } from "./accountActions";
import { DiscoveryForm } from "./DiscoveryForm";
import { Toggle } from "./Preferences";

export function Accounts(props: { session: Session; focusRequest: number }) {
  const [scanning, scan] = createSignal(false);
  const accounts = () => props.session.state().accounts;
  let provider: HTMLSelectElement;
  createEffect(() => {
    if (props.focusRequest) {
      scan(false);
      queueMicrotask(() => {
        provider?.scrollIntoView({ block: "center" });
        provider?.focus();
      });
    }
  });
  return (
    <Show
      when={!scanning()}
      fallback={
        <DiscoveryForm session={props.session} back={() => scan(false)} done={() => scan(false)} />
      }
    >
      <div class="account-list">
        <For each={accounts().map((a) => a.id)} fallback={<p class="muted">{t("empty")}</p>}>
          {(id, index) => (
            <Account
              session={props.session}
              account={accounts().find((a) => a.id === id)!}
              index={index()}
            />
          )}
        </For>
      </div>
      <AddForm session={props.session} providerRef={(element) => (provider = element)} />
      <button class="link" onClick={() => scan(true)}>
        {t("find")}
      </button>
    </Show>
  );
}

function Account(props: { session: Session; account: AccountView; index: number }) {
  const { backend, run, state, login } = props.session;
  const account = () => props.account;
  const id = account().id;
  const [confirm, setConfirm] = createSignal(false);
  let removeButton!: HTMLButtonElement;
  // Asking again is armed only briefly and only until a click elsewhere.
  createEffect(() => {
    if (!confirm()) return;
    const elsewhere = (event: PointerEvent) => {
      if (!removeButton.contains(event.target as Node)) setConfirm(false);
    };
    const timer = window.setTimeout(() => setConfirm(false), 6000);
    document.addEventListener("pointerdown", elsewhere, true);
    onCleanup(() => {
      window.clearTimeout(timer);
      document.removeEventListener("pointerdown", elsewhere, true);
    });
  });
  const reorder = (delta: number) =>
    run(backend.reorderAccounts(move(state().accounts, props.index, delta)));
  return (
    <section class="managed">
      <div class="line">
        <Glyph kind={account().kind} />
        <AccountName session={props.session} account={account()} />
        <span class="grow line">
          <Identity info={account().identity} class="muted" />
        </span>
        <span class="muted" title={account().errorDetail ?? undefined}>
          {t(account().status)}
        </span>
        <IconButton
          icon="up"
          label={t("up", { name: account().label })}
          disabled={!props.index}
          onClick={() => reorder(-1)}
        />
        <IconButton
          icon="down"
          label={t("down", { name: account().label })}
          disabled={props.index === state().accounts.length - 1}
          onClick={() => reorder(1)}
        />
      </div>
      <div class="line controls">
        <Toggle
          label={t("watch")}
          checked={account().enabled}
          change={(enabled) => run(backend.updateAccount(id, { enabled }))}
        />
        <Toggle
          label={t(state().platform === "macos" ? "inTrayMac" : "inTrayOther")}
          checked={account().inTray}
          change={(inTray) => run(backend.updateAccount(id, { inTray }))}
        />
        <Show when={!login(id)}>
          <button class="plain" onClick={() => run(backend.signIn(id))}>
            {t(signedIn(account()) ? "signInAgain" : "signIn")}
          </button>
        </Show>
        <button
          ref={removeButton}
          class="plain remove"
          aria-expanded={confirm()}
          onClick={() => (confirm() ? run(backend.removeAccount(id)) : setConfirm(true))}
          onBlur={() => setConfirm(false)}
        >
          {t("remove")}
        </button>
      </div>
      <Show when={confirm()}>
        <div role="alert" class="critical">
          {t("confirmRemove")}
        </div>
      </Show>
      <LoginCard session={props.session} id={id} />
    </section>
  );
}

function AddForm(props: { session: Session; providerRef: (element: HTMLSelectElement) => void }) {
  const { state, backend, run } = props.session;
  const [busy, setBusy] = createSignal(false);
  let provider!: HTMLSelectElement;
  let name!: HTMLInputElement;
  async function add() {
    setBusy(true);
    try {
      await backend.addAccount(provider.value as ProviderKind, name.value.trim() || null);
      name.value = "";
      provider.scrollIntoView({ block: "end" });
    } finally {
      setBusy(false);
    }
  }
  return (
    <form
      class="line add-form"
      onSubmit={(event) => {
        event.preventDefault();
        run(add());
      }}
    >
      <select
        aria-label={t("provider")}
        ref={(element) => {
          provider = element;
          props.providerRef(element);
        }}
      >
        <For each={providers(state().accounts)}>
          {(kind) => <option value={kind}>{t(kind)}</option>}
        </For>
      </select>
      <input class="grow" aria-label={t("name")} placeholder={t("name")} ref={name} />
      <button class="primary line" disabled={busy()} type="submit">
        <Icon name="add" />
        {t("add")}
      </button>
    </form>
  );
}
