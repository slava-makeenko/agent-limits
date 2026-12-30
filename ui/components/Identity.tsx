import { Show } from "solid-js";
import type { AccountIdentity } from "../api";
import { identity } from "../format";

/**
 * E-mail and plan. Only the e-mail shortens when room runs out: the plan is a must-keep
 * and stays whole after it. Always rendered, so rows keep their layout without one.
 */
export function Identity(props: { info: AccountIdentity | null; class?: string }) {
  return (
    <span
      class={`identity ${props.class ?? ""}`}
      title={identity(props.info, true) || undefined}
    >
      <Show when={props.info?.email}>
        <span class="truncate">{props.info?.email}</span>
      </Show>
      <Show when={props.info?.plan}>
        <span class="plan">
          {props.info?.email ? "\u00a0· " : ""}
          {props.info?.plan}
        </span>
      </Show>
    </span>
  );
}
