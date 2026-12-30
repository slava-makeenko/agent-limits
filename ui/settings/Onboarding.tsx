import { createSignal, For, Match, Show, Switch } from "solid-js";
import type { Session } from "../App";
import { LoginCard } from "../components/LoginCard";
import { t } from "../i18n";
import { Glyph } from "../icons";
import { Dial } from "../panel/Encoder";
import { DiscoveryForm } from "./DiscoveryForm";
import { Preferences } from "./Preferences";

const steps = ["welcome", "accounts", "preferences", "done"] as const;
const KINDS = ["codex", "claude", "antigravity"] as const;

export function Onboarding(props: { session: Session }) {
  const { state, backend, run } = props.session;
  const [step, setStep] = createSignal(0);
  const [valid, setValid] = createSignal(true);
  const [signIns, setSignIns] = createSignal<string[]>([]);
  const theme = () => state().settings.theme;
  const last = () => step() === steps.length - 1;
  function back() {
    setValid(true);
    if (step() === 1 && signIns().length) {
      setSignIns([]);
      return;
    }
    setStep((s) => s - 1);
  }
  function next() {
    if (last()) run(backend.completeOnboarding());
    else setStep((s) => s + 1);
  }
  function imported(ids: string[]) {
    if (ids.length) setSignIns(ids);
    else next();
  }
  return (
    <section class="wizard">
      <div class="line step">
        {/* The encoder deck prints its name on the bar; the other themes leave it bare. */}
        <span class="grow">{theme() === "encoder" ? t("app") : ""}</span>
        <span class="line marks" role="img" aria-label={t("step", { step: step() + 1 })}>
          <For each={steps}>
            {(_, i) => <span class="mark" classList={{ active: i() <= step() }} />}
          </For>
        </span>
      </div>
      <h1>{t(steps[step()]!)}</h1>
      <Show
        when={step() !== 1 || signIns().length}
        fallback={<DiscoveryForm session={props.session} wizard back={back} done={imported} />}
      >
        <div class="scroll">
          <Switch>
            <Match when={step() === 0}>
              <p class="intro">{t("intro")}</p>
              <Switch>
                <Match when={theme() === "encoder"}>
                  <div class="welcome-dials">
                    <For each={KINDS}>
                      {(kind) => (
                        <figure class={`encoder ${kind}`}>
                          <Dial value={100} />
                          <figcaption class="line">
                            <Glyph kind={kind} />
                            {t(kind)}
                          </figcaption>
                        </figure>
                      )}
                    </For>
                  </div>
                </Match>
                <Match when={theme() === "glass"}>
                  <ul class="providers-row">
                    <For each={KINDS}>
                      {(kind) => (
                        <li>
                          <Glyph kind={kind} />
                          <span aria-hidden="true">{t(kind)}</span>
                        </li>
                      )}
                    </For>
                  </ul>
                </Match>
              </Switch>
            </Match>
            <Match when={step() === 1}>
              <For each={signIns()}>
                {(id) => {
                  const account = () => state().accounts.find((a) => a.id === id);
                  return (
                    <Show when={account()}>
                      {(a) => (
                        <section class="provider">
                          <div class="line">
                            <Glyph kind={a().kind} />
                            <strong>{a().label}</strong>
                            <Show when={!props.session.login(id)}>{t(a().status)}</Show>
                          </div>
                          <LoginCard session={props.session} id={id} />
                        </section>
                      )}
                    </Show>
                  );
                }}
              </For>
            </Match>
            <Match when={step() === 2}>
              <Preferences session={props.session} validity={setValid} />
            </Match>
            <Match when={last()}>
              <p class="intro">{t(state().platform === "macos" ? "doneMac" : "doneOther")}</p>
            </Match>
          </Switch>
        </div>
        <footer class="line actions">
          <Show when={step() > 0}>
            <button onClick={back}>{t("back")}</button>
          </Show>
          <button class="primary" disabled={!valid()} onClick={next}>
            {t(last() ? "finish" : "continue")}
          </button>
        </footer>
      </Show>
    </section>
  );
}
