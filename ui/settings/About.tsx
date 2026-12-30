import { createSignal, Show } from "solid-js";
import type { UpdateInfo } from "../api";
import type { Session } from "../App";
import { t } from "../i18n";
import { Icon } from "../icons";

const repository = "https://github.com/slava-makeenko/agent-limits";

export function About(props: { session: Session }) {
  const { state, run, backend } = props.session;
  const [update, setUpdate] = createSignal<UpdateInfo | null>();
  const [busy, setBusy] = createSignal(false);
  async function check(install = false) {
    setBusy(true);
    try {
      if (install) await backend.installUpdate();
      setUpdate(await backend.checkForUpdate());
    } finally {
      setBusy(false);
    }
  }
  return (
    <section class="about">
      <h1>{t("app")}</h1>
      <p class="muted">{t("version", { version: state().version })}</p>
      <a
        href={repository}
        onClick={(e) => {
          e.preventDefault();
          run(backend.openUrl(repository));
        }}
      >
        {t("repository")}
      </a>
      <div class="line">
        <button disabled={busy()} onClick={() => run(check())}>
          {t("check")}
        </button>
        <Show
          when={busy()}
          fallback={
            <span role="status">
              <Show when={update()} fallback={update() === null && t("latest")}>
                {(info) => (
                  <span class="line">
                    {t("available", { version: info().version })}
                    <button class="primary" onClick={() => run(check(true))}>
                      {t("install")}
                    </button>
                  </span>
                )}
              </Show>
            </span>
          }
        >
          <Icon name="spinner" />
        </Show>
      </div>
    </section>
  );
}
