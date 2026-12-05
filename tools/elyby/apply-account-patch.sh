#!/usr/bin/env bash
# Apply patches/elyby-account.patch to a Horizon checkout, test it, and optionally push it.
#
# The patch is based on the fork's launcher 1.4.4 tree. The upstream GitLab account code has
# diverged, so the patch is applied with a three-way merge and conflicts are reported, never
# forced. Run it against a scratch clone; the work directory is disposable.
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
patch="$script_dir/../../patches/elyby-account.patch"
repo="${ELY_REPO:-https://gitlab.com/horizon-rust/horizon.git}"
ref="${ELY_REF:-main}"
workdir="${ELY_WORKDIR:-}"
branch="${ELY_BRANCH:-elyby-account-sync}"
report=""
run_tests=0
dry_run=0
push_remote=""

usage() {
    cat <<EOF
Apply the Ely.by account patch to a Horizon checkout.

Usage: $(basename "$0") [options]

  --repo URL        Git repository to apply the patch to
                    (default: $repo)
  --ref REF         Branch, tag or commit to start from (default: $ref)
  --patch FILE      Patch file (default: patches/elyby-account.patch)
  --workdir DIR     Scratch checkout (default: a fresh temporary directory)
  --branch NAME     Branch to create in the checkout (default: $branch)
  --test            Run 'cargo test --release --locked' in launcher/ after applying
  --push REMOTE     Push the branch to REMOTE after a successful apply (never main/master)
  --report FILE     Write a JSON report of the run to FILE
  --dry-run         Only check that the patch applies; change nothing
  -h, --help        Show this help

Environment: ELY_REPO, ELY_REF, ELY_WORKDIR, ELY_BRANCH, ELY_PATCH.
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --repo) repo="$2"; shift 2 ;;
        --ref) ref="$2"; shift 2 ;;
        --patch) patch="$2"; shift 2 ;;
        --workdir) workdir="$2"; shift 2 ;;
        --branch) branch="$2"; shift 2 ;;
        --test) run_tests=1; shift ;;
        --push) push_remote="$2"; shift 2 ;;
        --report) report="$2"; shift 2 ;;
        --dry-run) dry_run=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 64 ;;
    esac
done

case "$branch" in
    main|master) echo "refusing to use $branch as the work branch" >&2; exit 64 ;;
esac
[[ -f "$patch" ]] || { echo "patch not found: $patch" >&2; exit 66; }
patch=$(cd -- "$(dirname -- "$patch")" && pwd)/$(basename -- "$patch")
if [[ -z "$workdir" ]]; then
    workdir=$(mktemp -d "${TMPDIR:-/tmp}/elyby-account.XXXXXX")
fi
mkdir -p "$workdir"
if [[ ! -d "$workdir/.git" ]]; then
    git -C "$workdir" init -q
    git -C "$workdir" remote add origin "$repo"
else
    git -C "$workdir" remote set-url origin "$repo"
fi

base=""
commit=""
test_result="skipped"
push_result="skipped"
conflicts_file="$workdir/.elyby-conflicts"
: > "$conflicts_file"

write_report() {
    local status="$1"
    [[ -n "$report" ]] || return 0
    STATUS="$status" REPO="$repo" REF="$ref" BASE="$base" BRANCH="$branch" \
        PATCH="$patch" COMMIT="$commit" TEST_RESULT="$test_result" \
        PUSH_RESULT="$push_result" CONFLICTS_FILE="$conflicts_file" WORKDIR="$workdir" \
        APPLY_LOG="${apply_log:-}" \
        python3 - "$report" <<'PY'
import json, os, sys
conflicts = []
path = os.environ.get("CONFLICTS_FILE")
if path and os.path.exists(path):
    with open(path) as f:
        conflicts = [line.strip() for line in f if line.strip()]
error = ""
log = os.environ.get("APPLY_LOG")
lines = []
if log and os.path.exists(log):
    with open(log, errors="replace") as f:
        lines = [line.rstrip() for line in f]
    error = "\n".join(lines[-40:])
failed = set()
for line in lines:
    if line.startswith("error: patch failed: "):
        failed.add(line.split("error: patch failed: ", 1)[1].split(":", 1)[0])
    elif line.startswith("error: ") and line.endswith(": patch does not apply"):
        failed.add(line[len("error: "):-len(": patch does not apply")])
report = {
    "status": os.environ["STATUS"],
    "repo": os.environ["REPO"],
    "ref": os.environ["REF"],
    "base": os.environ["BASE"],
    "branch": os.environ["BRANCH"],
    "patch": os.environ["PATCH"],
    "workdir": os.environ["WORKDIR"],
    "commit": os.environ["COMMIT"],
    "test": os.environ["TEST_RESULT"],
    "push": os.environ["PUSH_RESULT"],
    "conflicts": conflicts,
    "failed": sorted(failed),
    "error": error,
}
with open(sys.argv[1], "w") as f:
    json.dump(report, f, indent=2)
    f.write("\n")
PY
}

echo "Fetching $repo $ref into $workdir"
if ! git -C "$workdir" fetch --depth=1 origin "$ref"; then
    write_report fetch-failed
    echo "could not fetch $ref from $repo" >&2
    exit 1
fi
git -C "$workdir" checkout -q -B "$branch" FETCH_HEAD
base=$(git -C "$workdir" rev-parse HEAD)

if [[ "$dry_run" -eq 1 ]]; then
    if git -C "$workdir" apply --check --whitespace=nowarn "$patch"; then
        write_report would-apply
        echo "patch applies to $base"
        exit 0
    fi
    write_report conflict
    echo "patch does not apply to $base" >&2
    exit 2
fi

echo "Applying $patch to $base"
apply_log="$workdir/.elyby-apply.log"
if ! git -C "$workdir" apply --3way --whitespace=nowarn "$patch" >"$apply_log" 2>&1; then
    git -C "$workdir" diff --name-only --diff-filter=U > "$conflicts_file" || true
    write_report conflict
    echo "patch did not apply cleanly; conflicts:" >&2
    cat "$conflicts_file" >&2
    echo "apply log: $apply_log" >&2
    exit 2
fi

if git -C "$workdir" diff --quiet && git -C "$workdir" diff --cached --quiet; then
    write_report up-to-date
    echo "the patch made no changes to $base"
    exit 0
fi

if [[ "$run_tests" -eq 1 ]]; then
    echo "Running cargo test --release --locked in $workdir/launcher"
    if (cd "$workdir/launcher" && cargo test --release --locked); then
        test_result="passed"
    else
        test_result="failed"
        write_report test-failed
        echo "tests failed" >&2
        exit 3
    fi
fi

git -C "$workdir" add -A
git -C "$workdir" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
    -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
    commit -q -m "Apply the Ely.by account patch" -m "Patch: $patch"
commit=$(git -C "$workdir" rev-parse HEAD)

if [[ -n "$push_remote" ]]; then
    echo "Pushing $branch to $push_remote"
    if git -C "$workdir" push "$push_remote" "HEAD:refs/heads/$branch"; then
        push_result="pushed"
    else
        push_result="failed"
        write_report push-failed
        echo "push failed" >&2
        exit 4
    fi
fi

write_report applied
echo "applied $patch to $base as $commit"
