import { createSignal, Show } from "solid-js";
import type { AccountView } from "../api";
import type { Session } from "../App";
import { t } from "../i18n";

export function AccountName(props: { account: AccountView; session: Session }) {
  const [editing, setEditing] = createSignal(false);
  /** Enter or Esc ended the edit: the name button takes the focus back. */
  let refocus = false;
  const rename = () => t("rename", { name: props.account.label });
  function handleKey(event: KeyboardEvent & { currentTarget: HTMLInputElement }) {
    if (event.isComposing || !["Enter", "Escape"].includes(event.key)) return;
    event.stopPropagation();
    event.preventDefault();
    if (event.key === "Enter") {
      props.session.run(
        props.session.backend.renameAccount(
          props.account.id,
          event.currentTarget.value.trim() || null,
        ),
      );
    }
    refocus = true;
    setEditing(false);
  }
  return (
    <Show
      when={editing()}
      fallback={
        <button
          class="label truncate"
          aria-label={rename()}
          onClick={() => setEditing(true)}
          ref={(button) => {
            if (!refocus) return;
            refocus = false;
            queueMicrotask(() => button.focus());
          }}
        >
          {props.account.label}
        </button>
      }
    >
      <input
        class="rename"
        aria-label={rename()}
        placeholder={t(props.account.kind)}
        ref={(input) => {
          input.value = props.account.customLabel ?? "";
          queueMicrotask(() => {
            input.focus();
            input.select();
          });
        }}
        onKeyDown={handleKey}
        onBlur={() => setEditing(false)}
      />
    </Show>
  );
}
