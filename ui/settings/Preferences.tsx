import { createEffect, createSignal, For, Show } from "solid-js";
import type { Settings } from "../api";
import type { Session } from "../App";
import { t, type Key } from "../i18n";

export function Toggle(props: {
  label: string;
  checked: boolean;
  disabled?: boolean;
  change: (value: boolean) => void;
}) {
  return (
    <label class="line toggle">
      <input
        type="checkbox"
        role="switch"
        checked={props.checked}
        disabled={props.disabled}
        onChange={(event) => props.change(event.currentTarget.checked)}
      />
      {props.label}
    </label>
  );
}

function Choice<T extends string>(props: {
  label: string;
  options: [T, Key][];
  value: T;
  change: (value: T) => void;
}) {
  return (
    <label class="line choice">
      <span class="grow">{props.label}</span>
      <select value={props.value} onChange={(e) => props.change(e.currentTarget.value as T)}>
        <For each={props.options}>{([value, key]) => <option value={value}>{t(key)}</option>}</For>
      </select>
    </label>
  );
}

/** Same values, whatever the key order. */
function sameSettings(a: Settings, b: Settings) {
  const stable = (value: unknown): unknown =>
    value && typeof value === "object"
      ? Object.fromEntries(
          Object.entries(value)
            .sort(([x], [y]) => (x < y ? -1 : 1))
            .map(([k, v]) => [k, stable(v)]),
        )
      : value;
  return JSON.stringify(stable(a)) === JSON.stringify(stable(b));
}

/**
 * The last edit the core hasn't shown back yet, and the queue that sends edits in order.
 * Module-wide, not per component: switching tabs re-creates the General tab, and a fresh
 * copy must not start from the old settings and undo an edit still on its way.
 */
const [pending, setPending] = createSignal<Settings>();
let saving = Promise.resolve();

export function Preferences(props: { session: Session; validity?: (valid: boolean) => void }) {
  const { state, backend, run } = props.session;
  const settings = () => pending() ?? state().settings;
  const [warning, setWarning] = createSignal(settings().warningThreshold);
  const [critical, setCritical] = createSignal(settings().criticalThreshold);
  const valid = () =>
    Number.isInteger(critical()) &&
    Number.isInteger(warning()) &&
    critical() >= 1 &&
    warning() <= 99 &&
    critical() < warning();
  function save(changes: Partial<Settings>) {
    if (!valid()) return;
    // Merge rapid changes against the last edit while the core is still saving it.
    const next = { ...settings(), ...changes };
    setPending(next);
    const command = saving.then(() => backend.updateSettings(next));
    run(command);
    const drop = () => {
      if (pending() === next) setPending(undefined);
    };
    // Kept until the core's state shows it (see the effect below); on failure, or if it
    // never does, the core's value wins.
    saving = command.then(
      () => void window.setTimeout(drop, 2000),
      drop,
    );
  }
  createEffect(() => {
    const sent = pending();
    if (sent && sameSettings(sent, state().settings)) setPending(undefined);
  });
  function thresholds() {
    props.validity?.(valid());
    save({ warningThreshold: warning(), criticalThreshold: critical() });
  }
  const notifications = () => settings().notifications;
  const mac = () => state().platform === "macos";
  return (
    <div class="preferences">
      <fieldset disabled={!valid()}>
        <Choice
          label={t("language")}
          value={settings().language}
          options={[
            ["system", "system"],
            ["en", "english"],
            ["ru", "russian"],
          ]}
          change={(language) => save({ language })}
        />
        <Choice
          label={t("theme")}
          value={settings().theme}
          options={[
            ["glass", "glass"],
            ["classic", "classic"],
            ["encoder", "encoder"],
          ]}
          change={(theme) => save({ theme })}
        />
        <Toggle
          label={t("launch")}
          checked={settings().launchAtLogin}
          change={(launchAtLogin) => save({ launchAtLogin })}
        />
      </fieldset>
      <fieldset>
        <div class="line thresholds">
          <span class="grow">{t("thresholds")}</span>
          <label>
            {t("warning")}
            <input
              type="number"
              min="1"
              max="99"
              value={warning()}
              aria-invalid={!valid()}
              onInput={(e) => {
                setWarning(e.currentTarget.valueAsNumber);
                thresholds();
              }}
            />
          </label>
          <label>
            {t("critical")}
            <input
              type="number"
              min="1"
              max="99"
              value={critical()}
              aria-invalid={!valid()}
              onInput={(e) => {
                setCritical(e.currentTarget.valueAsNumber);
                thresholds();
              }}
            />
          </label>
        </div>
        <Show when={!valid()}>
          <div role="alert" class="critical">
            {t("invalid")}
          </div>
        </Show>
      </fieldset>
      <fieldset disabled={!valid()}>
        <Toggle
          label={t("notifications")}
          checked={notifications().enabled}
          change={(enabled) => save({ notifications: { ...notifications(), enabled } })}
        />
        <div class="line kinds">
          <For each={["warning", "critical", "restored"] as const}>
            {(kind) => (
              <Toggle
                label={t(kind)}
                checked={notifications()[kind]}
                disabled={!notifications().enabled}
                change={(value) => save({ notifications: { ...notifications(), [kind]: value } })}
              />
            )}
          </For>
        </div>
      </fieldset>
      <fieldset disabled={!valid()}>
        <Choice
          label={t(mac() ? "trayMac" : "trayOther")}
          value={settings().trayMode}
          options={[
            ["perAccount", "perAccount"],
            ["combined", "combined"],
          ]}
          change={(trayMode) => save({ trayMode })}
        />
        <Choice
          label={t("headline")}
          value={settings().headline}
          options={[
            ["tightest", "tightest"],
            ["short", "short"],
          ]}
          change={(headline) => save({ headline })}
        />
      </fieldset>
    </div>
  );
}
