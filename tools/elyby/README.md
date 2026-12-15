# Ely.by and upstream account patches

This directory keeps the account work separate from the fork so it can be replayed and kept in
sync with the main repository, `https://github.com/horizon-rust/horizon` (its GitLab mirror is
`https://gitlab.com/horizon-rust/horizon`).

## Automation

`.github/workflows/account-sync.yml` runs daily (and on demand):

1. `sync-upstream-account.sh` fetches the main repository's `launcher/src/account.rs`,
   `account/session.rs` and `java_launch.rs`, and three-way merges them into this fork with the
   fork's files as "ours", so the offline gate and the Ely.by provider survive.
2. `cargo test --locked` runs in `launcher/`.
3. A clean, tested merge is pushed as `upstream-account-sync`, opened as a pull request and
   merged. The merge triggers `launcher-release`, which tags and builds the next launcher.
4. A conflict or a failing test opens an issue with the artifact; nothing is merged.

The main repository is only read; the fork is where the patches live.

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
  --repo https://github.com/SSIT2051/horizon-new-crack-.git \
  --ref main --test
```

## Installing and updating from the fork (curl)

The fork publishes launcher builds at
`https://github.com/SSIT2051/horizon-new-crack-/releases`. The updater detects the OS and CPU
(CachyOS/Arch is Linux x86_64, so it takes `horizon-launcher-linux-x86_64.tar.gz`) and verifies
the release's `SHA256SUMS` before replacing the binary.

Install once:

```bash
curl -fsSL https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.sh \
  | HORIZON_REPO=SSIT2051/horizon-new-crack- sh
```

Update:

```bash
curl -fsSL https://raw.githubusercontent.com/SSIT2051/horizon-new-crack-/elyby-auth/tools/elyby/update-launcher.sh \
  -o ~/.local/bin/update-horizon
chmod +x ~/.local/bin/update-horizon
update-horizon --check   # exit 1 when an update exists
update-horizon
```

`--dry-run` downloads and verifies without installing; `--tag` pins a release; `--install-dir`
installs somewhere else. The script resolves a symlinked launcher and keeps a `.bak` copy.

Daily automatic updates on CachyOS with a systemd user timer:

```ini
# ~/.config/systemd/user/horizon-update.service
[Unit]
Description=Update Horizon Offline Launcher

[Service]
Type=oneshot
ExecStart=%h/.local/bin/update-horizon
```

```ini
# ~/.config/systemd/user/horizon-update.timer
[Unit]
Description=Daily Horizon Offline Launcher update

[Timer]
OnCalendar=daily
Persistent=true

[Install]
WantedBy=timers.target
```

```bash
systemctl --user daemon-reload
systemctl --user enable --now horizon-update.timer
```

Or with cron: `0 6 * * * "$HOME/.local/bin/update-horizon" >> "$HOME/.local/state/horizon-update.log" 2>&1`.

On Windows, run the same script from Git Bash after installing with `install.ps1`:

```powershell
$env:HORIZON_REPO = "SSIT2051/horizon-new-crack-"
irm https://github.com/SSIT2051/horizon-new-crack-/releases/latest/download/install.ps1 | iex
```

### Where releases come from

`.github/workflows/upstream-sync.yml` runs daily. It merges the launcher upstream
(`gerdaroot/Horizon-Offline-Launcher`) into this fork, runs `cargo test --release --locked` in
`launcher/`, pushes the default branch, tags the tested commit as `launcher@X.Y.Z`, and
dispatches `.github/workflows/launcher.yml`. That workflow builds every platform and publishes
the release. The curl updater follows `releases/latest`, so the next timer run installs it; the
in-app **Update** button reads the same release list and installs the same patched build.

The first sync connected the fork's snapshot history to upstream commit `280c0ed`
(`patches/fork-base/COMMIT`). Every later run is an ordinary merge, so the fork's changes stay
while upstream launcher changes arrive: offline play, Ely.by sign-in, no Shop or Wardrobe, and
Discord Rich Presence. The release built from that merge is already the patched launcher; the
in-app **Update** button and `update-horizon` install it without patching anything on the
player's computer.

Game versions are separate: the launcher reads `horizon-rust/horizon`'s releases and Nightlies
directly and checks Horizon's signatures. A new game build, stable or nightly, does not need a
launcher release.

If `RELEASE_SIGNING_KEY` is set in the repository, launcher releases are signed as before. If it
is not set, they are published unsigned with a plain `SHA256SUMS`; both the curl updater and the
in-app updater check that checksum. Game Nightlies are always Horizon's signed builds.

Create a release by hand at any time:

```bash
git tag launcher@1.4.5
git push origin launcher@1.4.5
```

## Fork defaults

`launcher/fork-settings.json` is compiled into the launcher (`Settings::load`). Every key is a
default; the player's own `settings.json` is merged over it, key by key, so the player always
wins. Edit the file, cut a release, and new installs start with those values. Existing installs
keep the values already in their `settings.json`.

The shipped file sets `keep_versions` to 3 (the upstream default is 2) and makes the other
defaults explicit. Any key from `Settings` works, for example:

```json
{
  "keep_versions": 3,
  "appearance": "Dark",
  "glass": 8,
  "blur": 28,
  "game_args": "--render-distance 32",
  "dev_offline": true
}
```

`dev_offline` is the hidden offline-play switch; `game_args` is the extra game command line;
`glass` and `blur` are the glass look's tint (0–16) and blur (0–48 px). The player's Settings
page still changes all of these at run time.

## Keeping up with upstream

```bash
./tools/upstream/sync-launcher.sh --test --report sync.json
```

The script fetches `gerdaroot/Horizon-Offline-Launcher` and merges it into this checkout. The
fork's first upstream commit is in `patches/fork-base/COMMIT`; the first run created a merge
commit joining the two histories, and later runs are ordinary three-way merges. That means the
Ely.by provider, the offline player model and the launcher's updater changes stay in the fork
while upstream's launcher fixes come in.

A clean merge is tested and committed; with `--push origin` it is pushed to the current branch.
`--tag-release` tags the next `launcher@X.Y.Z` and dispatches the launcher build. Conflicts abort
the merge and are reported in `sync-report.json`; the workflow opens or updates the
"Upstream sync needs attention" issue.

`tools/elyby/sync-upstream-account.sh` still exists for a small, account-files-only merge from
`gitlab.com/horizon-rust/horizon`. The full launcher merge above is the normal path.

The fork deliberately keeps the offline player model and `GATE_OPEN`; upstream removed both.
If upstream edits the same regions, expect conflicts in `Accounts`, `play_as`/`play_as_with`,
`launch_for_game`/`launch_as`, and the `NoOwner` construction. Resolve them by keeping the
fork's offline behavior and taking upstream's connection, keyring, and expiry changes.
