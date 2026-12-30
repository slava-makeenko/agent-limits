import { createSignal, Match, Show, Switch } from "solid-js";
import type { Session } from "../App";
import { t } from "../i18n";
import { Icon } from "../icons";

export function LoginCard(props: { session: Session; id: string }) {
  const { backend, run } = props.session;
  return (
    <Show when={props.session.login(props.id)} keyed>
      {(event) => (
        <div class="login" role="status">
          <Switch>
            <Match when={event.phase === "started" || event.phase === "url"}>
              <div class="line">
                <Icon name="spinner" />
                <span class="grow">{t("loginPending")}</span>
                <button onClick={() => run(backend.cancelSignIn(props.id))}>{t("cancel")}</button>
              </div>
              {event.phase === "url" && (
                <div class="line">
                  <span class="grow">{t("loginHelp")}</span>
                  <button onClick={() => run(backend.openUrl(event.url))}>{t("open")}</button>
                  <CopyButton session={props.session} url={event.url} />
                </div>
              )}
            </Match>
            <Match when={event.phase === "succeeded"}>
              <span class="success">{t("ok")}</span>
            </Match>
            <Match when={event.phase === "cancelled" || event.phase === "failed"}>
              <div class="line">
                <span class="grow">
                  {event.phase === "failed" ? event.message : t("cancelled")}
                </span>
                <button onClick={() => run(backend.signIn(props.id))}>{t("retry")}</button>
              </div>
            </Match>
          </Switch>
        </div>
      )}
    </Show>
  );
}

function CopyButton(props: { session: Session; url: string }) {
  const [copied, setCopied] = createSignal(false);
  async function copy() {
    await navigator.clipboard.writeText(props.url);
    setCopied(true);
  }
  return (
    <button onClick={() => props.session.run(copy())}>{t(copied() ? "copied" : "copy")}</button>
  );
}
