# Ely.by and upstream account patches

This directory keeps the account work separate from the fork so it can be replayed and kept in
sync with `https://gitlab.com/horizon-rust/horizon`.

## Patches

| File | Base | What it does |
| --- | --- | --- |
| `patches/elyby-account.patch` | `280c0ed` (launcher 1.4.4) | The Ely.by provider: Yggdrasil sign-in and refresh, profile, skin/cape, CLI, glass UI, and the authlib-injector session handoff. |
| `patches/upstream-account-fixes.patch` | `ff7478b` (the Ely.by branch) | Account fixes taken from upstream GitLab: interleaved IPv4/IPv6 resolution with a 10 s connect timeout, a bounded keyring wait (#12179), saturating token expiry, and the upstream `NoOwner` keyring message. |

`patches/upstream-base/` holds the upstream account files the sync script last merged
(`patches/upstream-base/COMMIT` names the GitLab commit). It is the merge base for the next sync,
not a copy of the fork's files.

## Applying the patches

On a clean fork at `280c0ed`:

```bash
git apply --3way patches/elyby-account.patch
```

On the Ely.by branch:

```bash
git apply --3way patches/upstream-account-fixes.patch
```

`tools/elyby/apply-account-patch.sh` does the same in a scratch checkout and can test and push
the result:

```bash
./tools/elyby/apply-account-patch.sh \
  --repo https://github.com/gerdaroot/Horizon-Offline-Launcher.git \
  --ref main --test
```

## Keeping up with upstream

```bash
./tools/elyby/sync-upstream-account.sh --test --report sync.json
```

The script clones this repository into a temporary directory, fetches GitLab `main`, and
three-way merges these source files, using `patches/upstream-base/` as the base:

- `launcher/src/account.rs`
- `launcher/src/account/session.rs`
- `launcher/src/java_launch.rs`

Tests stay with the fork: they cover the offline player model and Ely.by, and upstream's test
files diverge too far to merge mechanically.

A clean merge is tested and committed on `upstream-account-sync`; the upstream base is updated
in the same commit, so the next run only sees new upstream changes. The branch is replaced on
each run (`--push` forces it). Conflicts are reported and left with markers under
`<workdir>/.conflicts/`; the script exits 2 without changing the repository. Pass
`--push origin` to push the branch, or run `.github/workflows/upstream-account-sync.yml` weekly.

The fork deliberately keeps the offline player model and `GATE_OPEN`; upstream removed both.
If upstream edits the same regions, expect conflicts in `Accounts`, `play_as`/`play_as_with`,
`launch_for_game`/`launch_as`, and the `NoOwner` construction. Resolve them by keeping the
fork's offline behavior and taking upstream's connection, keyring, and expiry changes.
