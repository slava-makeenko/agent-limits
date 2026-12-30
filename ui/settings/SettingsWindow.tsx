import { createEffect, createSignal, For, Match, Show, Switch } from "solid-js";
import type { SettingsSection } from "../api";
import type { Session } from "../App";
import { t } from "../i18n";
import { About } from "./About";
import { Accounts } from "./Accounts";
import { Onboarding } from "./Onboarding";
import { Preferences } from "./Preferences";

export function SettingsWindow(props: {
  session: Session;
  navigation?: { section: SettingsSection };
}) {
  const [section, select] = createSignal<SettingsSection>("accounts");
  const [focusRequest, requestFocus] = createSignal(0);
  createEffect(() => {
    if (!props.navigation) return;
    select(props.navigation.section);
    if (props.navigation.section === "accounts") requestFocus((n) => n + 1);
  });
  return (
    <main class="settings">
      <Show
        when={props.session.state().settings.onboardingCompleted}
        fallback={<Onboarding session={props.session} />}
      >
        <nav class="line" aria-label={t("settings")}>
          <For each={["accounts", "general", "about"] as const}>
            {(tab) => (
              <button
                class="plain"
                aria-current={section() === tab ? "page" : undefined}
                onClick={() => {
                  requestFocus(0);
                  select(tab);
                }}
              >
                {t(tab)}
              </button>
            )}
          </For>
        </nav>
        <div class="content">
          <Switch>
            <Match when={section() === "accounts"}>
              <Accounts session={props.session} focusRequest={focusRequest()} />
            </Match>
            <Match when={section() === "general"}>
              <Preferences session={props.session} />
            </Match>
            <Match when={section() === "about"}>
              <About session={props.session} />
            </Match>
          </Switch>
        </div>
      </Show>
    </main>
  );
}
