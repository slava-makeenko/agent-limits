import { createSignal, For, onMount, Show } from "solid-js";
import type { Discovery, ProviderKind } from "../api";
import type { Session } from "../App";
import { installHint } from "../format";
import { t } from "../i18n";
import { Glyph, Icon, IconButton } from "../icons";
import { importSelection, type Extra, type Selection } from "./accountActions";

export function DiscoveryForm(props: {
  session: Session;
  wizard?: boolean;
  back: () => void;
  done: (ids: string[]) => void;
}) {
  const { backend, run, state } = props.session;
  const [discovery, setDiscovery] = createSignal<Discovery>();
  const [extras, setExtras] = createSignal<Extra[]>([]);
  const [busy, setBusy] = createSignal(false);
  const [failed, setFailed] = createSignal(false);
  let rows: Selection[] = [];
  async function scan() {
    setFailed(false);
    try {
      const result = await backend.discover();
      rows = result.accounts
        .filter((a) => props.wizard || !a.alreadyAdded)
        .map((a) => ({
          ...a,
          checked: a.signedIn || a.alreadyAdded,
          label: a.suggestedLabel ?? "",
        }));
      setDiscovery(result);
    } catch (error) {
      setFailed(true);
      throw error;
    }
  }
  onMount(() => run(scan()));
  async function submit() {
    setBusy(true);
    try {
      props.done(
        await importSelection(backend, rows, extras(), run, (extra) =>
          setExtras((prev) => prev.filter((item) => item !== extra)),
        ),
      );
    } finally {
      setBusy(false);
    }
  }
  function another(kind: ProviderKind) {
    setExtras((prev) => [...prev, { kind, label: "" }]);
  }
  return (
    <>
      <div class="discovery scroll">
        <Show
          when={discovery()}
          fallback={
            <Show
              when={failed()}
              fallback={
                <p class="line" role="status">
                  <Icon name="spinner" />
                  {t("searching")}
                </p>
              }
            >
              <button onClick={() => run(scan())}>{t("retry")}</button>
            </Show>
          }
        >
          {(result) => (
            <fieldset disabled={busy()}>
              <Show when={!props.wizard && !rows.length}>
                <p class="muted">{t("noMore")}</p>
              </Show>
              <For each={result().providers}>
                {(provider) => (
                  <section class="provider">
                    <div class="line">
                      <Glyph kind={provider.kind} />
                      <strong>{t(provider.kind)}</strong>
                      <span class="muted truncate" title={provider.path ?? undefined}>
                        {provider.installed
                          ? t("found", { path: provider.path ?? "" })
                          : t("missing")}
                      </span>
                    </div>
                    <Show when={!provider.installed}>
                      <code>{installHint(provider.kind, state().platform)}</code>
                    </Show>
                    <For each={rows.filter((row) => row.kind === provider.kind)}>
                      {(row) => <FoundRow row={row} />}
                    </For>
                    <For each={extras().filter((row) => row.kind === provider.kind)}>
                      {(extra) => (
                        <div class="line extra">
                          <input
                            aria-label={t("name")}
                            placeholder={t("name")}
                            onInput={(e) => (extra.label = e.currentTarget.value)}
                            ref={(input) => queueMicrotask(() => input.focus())}
                          />
                          <IconButton
                            icon="close"
                            label={t("remove")}
                            onClick={() =>
                              setExtras((prev) => prev.filter((item) => item !== extra))
                            }
                          />
                        </div>
                      )}
                    </For>
                    <Show when={provider.supportsMultipleAccounts}>
                      <button class="link line" onClick={() => another(provider.kind)}>
                        <Icon name="add" />
                        {t("another")}
                      </button>
                    </Show>
                  </section>
                )}
              </For>
            </fieldset>
          )}
        </Show>
      </div>
      <footer class="line actions">
        <button disabled={busy()} onClick={props.back}>
          {t(props.wizard ? "back" : "cancel")}
        </button>
        <button class="primary" disabled={!discovery() || busy()} onClick={() => run(submit())}>
          {t(props.wizard ? "continue" : "import")}
        </button>
      </footer>
    </>
  );
}

function FoundRow(props: { row: Selection }) {
  const row = props.row;
  return (
    <div class="line found" title={row.home ?? undefined}>
      <input
        type="checkbox"
        checked={row.checked}
        disabled={row.alreadyAdded}
        aria-label={row.email || row.home || t(row.kind)}
        onChange={(event) => {
          row.checked = event.currentTarget.checked;
        }}
      />
      <input
        aria-label={t("name")}
        placeholder={t(row.kind)}
        value={row.label}
        disabled={row.alreadyAdded}
        onInput={(event) => (row.label = event.currentTarget.value)}
      />
      <span class="truncate muted">{row.signedIn ? (row.email ?? t("ok")) : t("signedOut")}</span>
    </div>
  );
}
