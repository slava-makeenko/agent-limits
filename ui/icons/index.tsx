import type { ProviderKind } from "../api";
import { t } from "../i18n";

const paths = {
  add: "M12 4v16M4 12h16",
  refresh: "M20 5v6h-6M4 19v-6h6M20 11a8 8 0 0 0-14-4M4 13a8 8 0 0 0 14 4",
  settings:
    "M10 2h4l.7 2.6 2 .9 2.5-1.2 2 3.4-2 2v4.6l2 2-2 3.4-2.5-1.2-2 .9L14 22h-4l-.7-2.6-2-.9-2.5 1.2-2-3.4 2-2V9.7l-2-2 2-3.4 2.5 1.2 2-.9Z M15.5 12a3.5 3.5 0 1 1-7 0 3.5 3.5 0 1 1 7 0",
  up: "M12 20V4m-7 7 7-7 7 7",
  down: "M12 4v16m-7-7 7 7 7-7",
  close: "M6 6l12 12M6 18 18 6",
  warning: "M12 3 2 21h20ZM12 10v4m0 3v.1",
  spinner: "M12 3a9 9 0 1 1-9 9",
  codex: "M7 2h10q5 0 5 5v10q0 5-5 5H7q-5 0-5-5V7q0-5 5-5ZM7 8l4 4-4 4m6 0h4",
  claude: "M12 2v20M2 12h20M5 5l14 14M5 19 19 5",
  antigravity: "M3 19Q8 14 12 4Q16 14 21 19",
};
type IconName = keyof typeof paths;

export function Icon(props: { name: IconName; spinning?: boolean }) {
  return (
    <svg
      class="icon"
      classList={{ spin: props.spinning || props.name === "spinner" }}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      stroke-width="2"
      stroke-linecap="round"
      stroke-linejoin="round"
      aria-hidden="true"
    >
      <path d={paths[props.name]} />
    </svg>
  );
}

export function Glyph(props: { kind: ProviderKind }) {
  return (
    <span class={`glyph ${props.kind}`} title={t(props.kind)} role="img" aria-label={t(props.kind)}>
      <Icon name={props.kind} />
    </span>
  );
}

export function IconButton(props: {
  icon: IconName;
  label: string;
  onClick: () => void;
  disabled?: boolean;
  spinning?: boolean;
}) {
  return (
    <button
      class="icon-button"
      type="button"
      aria-label={props.label}
      title={props.label}
      onClick={props.onClick}
      disabled={props.disabled}
    >
      <Icon name={props.icon} spinning={props.spinning} />
    </button>
  );
}
