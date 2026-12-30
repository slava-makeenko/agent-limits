import type { AccountView, Backend, DiscoveredAccount, ProviderKind } from "../api";

export function move(accounts: AccountView[], index: number, delta: number) {
  const ids = accounts.map((a) => a.id);
  const [id] = ids.splice(index, 1);
  ids.splice(index + delta, 0, id!);
  return ids;
}

export function providers(accounts: AccountView[]): ProviderKind[] {
  return accounts.some((a) => a.kind === "antigravity")
    ? ["codex", "claude"]
    : ["codex", "claude", "antigravity"];
}

export function signedIn(account: AccountView) {
  return (
    account.status === "ok" ||
    account.status === "noData" ||
    (!!account.identity && account.status !== "signedOut")
  );
}

export interface Selection extends DiscoveredAccount {
  checked: boolean;
  label: string;
}

export interface Extra {
  kind: ProviderKind;
  label: string;
}

export async function importSelection(
  backend: Backend,
  rows: Selection[],
  extras: Extra[],
  run: (command: Promise<unknown>) => void,
  created: (extra: Extra) => void = () => {},
) {
  const selected = rows.filter((row) => row.checked && !row.alreadyAdded);
  await backend.importAccounts(
    selected.map(({ kind, home, label }) => ({ kind, home, label: label.trim() || null })),
  );
  const ids: string[] = [];
  for (const row of extras) {
    ids.push(await backend.addAccount(row.kind, row.label.trim() || null));
    // Out of the form at once: a retry after a later failure must not add it again.
    created(row);
  }
  const unsigned = selected.filter((row) => !row.signedIn);
  if (unsigned.length) {
    const { accounts } = await backend.getState();
    for (const row of unsigned) {
      const account = accounts.find((a) => a.kind === row.kind && a.home === row.home);
      if (account && account.status !== "ok") {
        run(backend.signIn(account.id));
        ids.push(account.id);
      }
    }
  }
  return ids;
}
