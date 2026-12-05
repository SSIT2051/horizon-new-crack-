#!/usr/bin/env bash
# Merge the upstream (gitlab.com/horizon-rust/horizon) account fixes into a scratch clone of this
# fork, test them, and optionally push a branch. The merge base is patches/upstream-base, the
# upstream account files as of the last sync, so only new upstream changes are considered.
#
# Conflicts are reported, never forced. The scratch clone keeps the merged files (with markers)
# under .conflicts/ for review.
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(git -C "$script_dir" rev-parse --show-toplevel)
upstream_repo="${UPSTREAM_REPO:-https://gitlab.com/horizon-rust/horizon.git}"
upstream_ref="${UPSTREAM_REF:-main}"
branch="${SYNC_BRANCH:-upstream-account-sync}"
run_tests=0
push_remote=""
workdir=""
report=""
dry_run=0

files=(
    launcher/src/account.rs
    launcher/src/account/session.rs
    launcher/src/java_launch.rs
)

usage() {
    cat <<EOF
Merge upstream Horizon account fixes into a scratch clone of this fork.

Usage: $(basename "$0") [options]

  --upstream-repo URL  Upstream repository (default: $upstream_repo)
  --upstream-ref REF   Upstream branch or tag (default: $upstream_ref)
  --branch NAME        Branch to create in the scratch clone (default: $branch)
  --workdir DIR        Scratch clone (default: a fresh temporary directory)
  --test               Run 'cargo test --locked' in launcher/ before committing
  --push REMOTE        Push the branch to REMOTE after a successful sync
  --report FILE        Write a JSON report of the run to FILE
  --dry-run            Merge and report only; do not write or commit
  -h, --help           Show this help

Environment: UPSTREAM_REPO, UPSTREAM_REF, SYNC_BRANCH.
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --upstream-repo) upstream_repo="$2"; shift 2 ;;
        --upstream-ref) upstream_ref="$2"; shift 2 ;;
        --branch) branch="$2"; shift 2 ;;
        --workdir) workdir="$2"; shift 2 ;;
        --test) run_tests=1; shift ;;
        --push) push_remote="$2"; shift 2 ;;
        --report) report="$2"; shift 2 ;;
        --dry-run) dry_run=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 64 ;;
    esac
done

case "$branch" in
    main|master) echo "refusing to use $branch as the sync branch" >&2; exit 64 ;;
esac
[[ -d "$repo_root/patches/upstream-base" ]] || {
    echo "missing $repo_root/patches/upstream-base" >&2
    exit 66
}
for f in "${files[@]}"; do
    [[ -f "$repo_root/patches/upstream-base/$f" ]] || {
        echo "missing merge base for $f" >&2
        exit 66
    }
done

if [[ -z "$workdir" ]]; then
    workdir=$(mktemp -d "${TMPDIR:-/tmp}/horizon-upstream-sync.XXXXXX")
fi
base_branch=$(git -C "$repo_root" rev-parse --abbrev-ref HEAD)
git clone --quiet --local "$repo_root" "$workdir"
git -C "$workdir" checkout --quiet -B "$branch" "$base_branch"
# A shallow source makes git clone ignore --local and record the local path as origin; point the
# scratch clone back at the real remote so --push origin goes where the caller expects.
origin_url=$(git -C "$repo_root" remote get-url origin 2>/dev/null || true)
if [[ -n "$origin_url" ]]; then
    git -C "$workdir" remote set-url origin "$origin_url"
fi
printf '.upstream/\n.changed.list\n.conflicts.list\n' >> "$workdir/.git/info/exclude"

upstream_dir="$workdir/.upstream"
git init --quiet "$upstream_dir"
git -C "$upstream_dir" remote add origin "$upstream_repo"
if ! git -C "$upstream_dir" fetch --quiet --depth=1 origin "$upstream_ref"; then
    echo "could not fetch $upstream_ref from $upstream_repo" >&2
    exit 1
fi
git -C "$upstream_dir" checkout --quiet FETCH_HEAD
upstream_commit=$(git -C "$upstream_dir" rev-parse HEAD)

conflicts_file="$workdir/.conflicts.list"
: > "$conflicts_file"
changed_file="$workdir/.changed.list"
: > "$changed_file"
for f in "${files[@]}"; do
    base="$repo_root/patches/upstream-base/$f"
    ours="$workdir/$f"
    theirs="$upstream_dir/$f"
    merged="$workdir/.merged"
    if git merge-file -p --diff3 "$ours" "$base" "$theirs" > "$merged"; then
        if ! cmp -s "$ours" "$merged"; then
            echo "$f" >> "$changed_file"
            [[ "$dry_run" -eq 1 ]] || cp "$merged" "$ours"
        fi
    else
        mkdir -p "$workdir/.conflicts/$(dirname "$f")"
        cp "$merged" "$workdir/.conflicts/$f"
        echo "$f" >> "$conflicts_file"
    fi
done
rm -f "$workdir/.merged"

write_report() {
    local status="$1"
    [[ -n "$report" ]] || return 0
    STATUS="$status" UPSTREAM_REPO="$upstream_repo" UPSTREAM_REF="$upstream_ref" \
        UPSTREAM_COMMIT="$upstream_commit" BASE_BRANCH="$base_branch" BRANCH="$branch" \
        WORKDIR="$workdir" CHANGED_FILE="$changed_file" CONFLICTS_FILE="$conflicts_file" \
        COMMIT="${commit:-}" TEST_RESULT="${test_result:-skipped}" PUSH_RESULT="${push_result:-skipped}" \
        python3 - "$report" <<'PY'
import json, os, sys

def lines(path):
    if not path or not os.path.exists(path):
        return []
    with open(path) as f:
        return [line.strip() for line in f if line.strip()]

report = {
    "status": os.environ["STATUS"],
    "upstream_repo": os.environ["UPSTREAM_REPO"],
    "upstream_ref": os.environ["UPSTREAM_REF"],
    "upstream_commit": os.environ["UPSTREAM_COMMIT"],
    "base_branch": os.environ["BASE_BRANCH"],
    "branch": os.environ["BRANCH"],
    "workdir": os.environ["WORKDIR"],
    "changed": lines(os.environ.get("CHANGED_FILE")),
    "conflicts": lines(os.environ.get("CONFLICTS_FILE")),
    "commit": os.environ.get("COMMIT", ""),
    "test": os.environ.get("TEST_RESULT", "skipped"),
    "push": os.environ.get("PUSH_RESULT", "skipped"),
}
with open(sys.argv[1], "w") as f:
    json.dump(report, f, indent=2)
    f.write("\n")
PY
}

if [[ -s "$conflicts_file" ]]; then
    write_report conflict
    echo "upstream account files conflict; review:" >&2
    sed 's#^#  #' "$conflicts_file" >&2
    echo "merged files with markers: $workdir/.conflicts/" >&2
    exit 2
fi

if [[ ! -s "$changed_file" ]]; then
    write_report up-to-date
    echo "no upstream account changes since $upstream_commit"
    exit 0
fi

if [[ "$dry_run" -eq 1 ]]; then
    write_report would-sync
    echo "upstream account changes would be applied:"
    sed 's#^#  #' "$changed_file"
    exit 0
fi

if [[ "$run_tests" -eq 1 ]]; then
    echo "Running cargo test --locked in $workdir/launcher"
    if (cd "$workdir/launcher" && cargo test --locked); then
        test_result="passed"
    else
        test_result="failed"
        write_report test-failed
        echo "tests failed" >&2
        exit 3
    fi
fi

for f in "${files[@]}"; do
    cp "$upstream_dir/$f" "$workdir/patches/upstream-base/$f"
done
printf '%s\n' "$upstream_commit" > "$workdir/patches/upstream-base/COMMIT"

git -C "$workdir" add "${files[@]}" patches/upstream-base
git -C "$workdir" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
    -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
    commit --quiet -m "Sync upstream account fixes" -m "Upstream: $upstream_commit"
commit=$(git -C "$workdir" rev-parse HEAD)

if [[ -n "$push_remote" ]]; then
    echo "Pushing $branch to $push_remote"
    if git -C "$workdir" push --force "$push_remote" "HEAD:refs/heads/$branch"; then
        push_result="pushed"
    else
        push_result="failed"
        write_report push-failed
        echo "push failed" >&2
        exit 4
    fi
fi

write_report synced
echo "synced upstream $upstream_commit into $commit"
