import type { AccountView } from "../api";
import { t } from "../i18n";
import { headline } from "./meters";

const R = 19;
const CIRCLE = 2 * Math.PI * R;
/** The dial turns through 270°, from bottom left (0%) over the top to bottom right (100%). */
const SWEEP = CIRCLE * 0.75;
const TICKS = Array.from({ length: 11 }, (_, i) => 135 + i * 27);

/** The dial alone: ticks, track, the arc and pointer at `value` (0–100), the cap. */
export function Dial(props: { value: number }) {
  return (
    <svg class="dial" viewBox="0 0 48 48" aria-hidden="true">
      {TICKS.map((angle) => {
        const rad = (angle * Math.PI) / 180;
        return (
          <line
            class="tick"
            x1={24 + 21.6 * Math.cos(rad)}
            y1={24 + 21.6 * Math.sin(rad)}
            x2={24 + 23.4 * Math.cos(rad)}
            y2={24 + 23.4 * Math.sin(rad)}
          />
        );
      })}
      <circle
        class="track"
        cx="24"
        cy="24"
        r={R}
        stroke-dasharray={`${SWEEP} ${CIRCLE}`}
        transform="rotate(135 24 24)"
      />
      <circle
        class="arc"
        cx="24"
        cy="24"
        r={R}
        stroke-dasharray={`${SWEEP} ${CIRCLE}`}
        style={{ "stroke-dashoffset": `${SWEEP * (1 - props.value / 100)}` }}
        transform="rotate(135 24 24)"
      />
      <circle class="cap" cx="24" cy="24" r="13.5" />
      <line
        class="pointer"
        x1="24"
        y1="19"
        x2="24"
        y2="12.5"
        style={{ transform: `rotate(${props.value * 2.7 - 135}deg)` }}
      />
    </svg>
  );
}

/** One account's tightest window as an encoder: arc and pointer at the share left. */
export function Encoder(props: { account: AccountView; now: number; plate: boolean }) {
  const window = () => headline(props.account, props.now);
  const value = () => Math.min(100, Math.max(0, window()?.remainingPercent ?? 0));
  const level = () => window()?.level ?? "normal";
  const shown = () => (window() ? String(Math.round(value())) : "—");
  return (
    // One class string: Solid's classList and a changing class attribute overwrite each other.
    <figure
      class={[
        "encoder",
        props.account.kind,
        level(),
        (props.account.stale || props.account.status === "error" || !window()) && "dim",
        !window() && "no-reading",
      ]
        .filter(Boolean)
        .join(" ")}
      aria-label={`${props.account.label}: ${window() ? t("remaining", { percent: shown() }) : "—"}`}
    >
      <Dial value={value()} />
      <span class="value" classList={{ plate: props.plate }}>
        {shown()}
      </span>
      <figcaption
        classList={{ word: !/\s/.test(props.account.label.trim()) }}
        title={props.account.label}
      >
        {props.account.label}
      </figcaption>
    </figure>
  );
}
