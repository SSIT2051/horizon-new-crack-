#!/usr/bin/env bash
# Merge the launcher upstream (gerdaroot/Horizon-Offline-Launcher) into this fork, run the
# launcher tests, push the result, and optionally tag a launcher release.
#
# The fork started as a snapshot of upstream 280c0ed plus the Ely.by/offline changes. The first
# run connects the two histories with a merge commit whose second parent is that base; later runs
# are ordinary merges, so upstream changes and the fork's patches meet in one three-way merge.
#
# Conflicts are reported, never forced. The merge is aborted so the checkout is unchanged.
set -euo pipefail

script_dir=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
repo_root=$(git -C "$script_dir" rev-parse --show-toplevel)
upstream_repo="${UPSTREAM_REPO:-https://github.com/gerdaroot/Horizon-Offline-Launcher.git}"
upstream_ref="${UPSTREAM_REF:-main}"
branch="${SYNC_BRANCH:-$(git -C "$repo_root" rev-parse --abbrev-ref HEAD)}"
base_commit_file="${FORK_BASE_FILE:-patches/fork-base/COMMIT}"
run_tests=0
test_result="skipped"
connected=0
push_remote=""
tag_release=0
report=""
dry_run=0

usage() {
    cat <<EOF
Merge launcher upstream changes into this fork.

Usage: $(basename "$0") [options]

  --upstream-repo URL  Upstream repository (default: $upstream_repo)
  --upstream-ref REF   Upstream branch or tag (default: $upstream_ref)
  --branch NAME        Branch to push (default: the current branch)
  --base-commit SHA    First upstream commit this fork is based on (default: $base_commit_file)
  --test               Run 'cargo test --release --locked' in launcher/ before committing
  --push REMOTE        Push the merge to REMOTE
  --tag-release        Tag and dispatch a launcher@X.Y.Z release after a pushed merge
  --report FILE        Write a JSON report to FILE
  --dry-run            Merge and report only; do not commit, push or tag
  -h, --help           Show this help

Environment: UPSTREAM_REPO, UPSTREAM_REF, SYNC_BRANCH, FORK_BASE_FILE.
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --upstream-repo) upstream_repo="$2"; shift 2 ;;
        --upstream-ref) upstream_ref="$2"; shift 2 ;;
        --branch) branch="$2"; shift 2 ;;
        --base-commit) base_commit_file="$2"; shift 2 ;;
        --test) run_tests=1; shift ;;
        --push) push_remote="$2"; shift 2 ;;
        --tag-release) tag_release=1; shift ;;
        --report) report="$2"; shift 2 ;;
        --dry-run) dry_run=1; shift ;;
        -h|--help) usage; exit 0 ;;
        *) echo "unknown option: $1" >&2; usage >&2; exit 64 ;;
    esac
done

git -C "$repo_root" diff --quiet || {
    echo "the checkout has uncommitted changes; commit or stash them first" >&2
    exit 65
}

base_file="$repo_root/$base_commit_file"
[[ -f "$base_file" ]] || {
    echo "missing upstream base commit: $base_file" >&2
    exit 66
}
base_commit=$(tr -d '[:space:]' < "$base_file")

git -C "$repo_root" remote get-url upstream >/dev/null 2>&1 \
    || git -C "$repo_root" remote add upstream "$upstream_repo"
git -C "$repo_root" remote set-url upstream "$upstream_repo"

if ! git -C "$repo_root" fetch --no-tags upstream "$upstream_ref"; then
    echo "could not fetch $upstream_ref from $upstream_repo" >&2
    exit 1
fi
upstream_commit=$(git -C "$repo_root" rev-parse FETCH_HEAD)
if ! git -C "$repo_root" cat-file -e "$base_commit^{commit}" 2>/dev/null; then
    git -C "$repo_root" fetch --no-tags upstream "$base_commit" || {
        echo "could not fetch the fork base $base_commit" >&2
        exit 1
    }
fi

conflicts_file="$repo_root/.upstream-conflicts"
: > "$conflicts_file"

# One-time connection: the fork root is a snapshot, not a commit on upstream's history.
if ! git -C "$repo_root" merge-base HEAD "$upstream_commit" >/dev/null 2>&1; then
    echo "Connecting this fork to upstream $base_commit"
    if [[ "$dry_run" -eq 1 ]]; then
        echo "dry run: would create the connection merge commit"
        exit 0
    fi
    git -C "$repo_root" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
        -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
        merge --allow-unrelated-histories -s ours "$base_commit" \
        -m "Connect fork history to upstream $base_commit"
    connected=1
fi

before=$(git -C "$repo_root" rev-parse HEAD)
echo "Merging upstream $upstream_commit into $branch"
if ! git -C "$repo_root" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
    -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
    merge --no-commit --no-ff "$upstream_commit"; then
    git -C "$repo_root" diff --name-only --diff-filter=U | tee "$conflicts_file" >&2
    git -C "$repo_root" merge --abort
    echo "upstream conflicts; review the files above" >&2
    if [[ -n "$report" ]]; then
        python3 - "$report" "$upstream_commit" "$branch" "$conflicts_file" <<'PY'
import json, os, sys
report, commit, branch, conflicts = sys.argv[1:5]
files = [line.strip() for line in open(conflicts) if line.strip()] if os.path.exists(conflicts) else []
json.dump({"status": "conflict", "upstream_commit": commit, "branch": branch,
           "conflicts": files, "changed": [], "test": "skipped", "push": "skipped",
           "tag": ""}, open(report, "w"), indent=2)
open(report, "a").write("\n")
PY
    fi
    exit 2
fi

changed_file="$repo_root/.upstream-changed"
git -C "$repo_root" diff --name-only "$before" > "$changed_file"
if [[ ! -s "$changed_file" ]]; then
    git -C "$repo_root" merge --abort 2>/dev/null || true
    echo "already up to date with upstream $upstream_commit"
    if [[ "$connected" -eq 1 && -n "$push_remote" ]]; then
        git -C "$repo_root" push "$push_remote" "HEAD:refs/heads/$branch"
    fi
    if [[ -n "$report" ]]; then
        python3 - "$report" "$upstream_commit" "$branch" <<'PY'
import json, sys
report, commit, branch = sys.argv[1:4]
json.dump({"status": "up-to-date", "upstream_commit": commit, "branch": branch,
           "conflicts": [], "changed": [], "test": "skipped", "push": "skipped",
           "tag": ""}, open(report, "w"), indent=2)
open(report, "a").write("\n")
PY
    fi
    exit 0
fi

echo "Upstream changes:"
sed 's#^#  #' "$changed_file"

if [[ "$run_tests" -eq 1 ]]; then
    echo "Running cargo test --release --locked in launcher/"
    if (cd "$repo_root/launcher" && cargo test --release --locked); then
        test_result="passed"
    else
        git -C "$repo_root" merge --abort
        echo "tests failed; merge aborted" >&2
        if [[ -n "$report" ]]; then
            python3 - "$report" "$upstream_commit" "$branch" "$changed_file" <<'PY'
import json, sys
report, commit, branch, changed = sys.argv[1:5]
files = [line.strip() for line in open(changed) if line.strip()]
json.dump({"status": "test-failed", "upstream_commit": commit, "branch": branch,
           "conflicts": [], "changed": files, "test": "failed", "push": "skipped",
           "tag": ""}, open(report, "w"), indent=2)
open(report, "a").write("\n")
PY
        fi
        exit 3
    fi
fi

if [[ "$dry_run" -eq 1 ]]; then
    git -C "$repo_root" merge --abort
    echo "dry run: merge and tests passed; not committed"
    exit 0
fi

git -C "$repo_root" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
    -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
    commit --no-edit -m "Sync launcher upstream $upstream_commit"
commit=$(git -C "$repo_root" rev-parse HEAD)

push_result="skipped"
if [[ -n "$push_remote" ]]; then
    echo "Pushing $branch to $push_remote"
    if git -C "$repo_root" push "$push_remote" "HEAD:refs/heads/$branch"; then
        push_result="pushed"
    else
        push_result="failed"
        echo "push failed" >&2
        exit 4
    fi
fi

tag=""
if [[ "$tag_release" -eq 1 && "$push_result" == "pushed" ]]; then
    launcher_changed=$(git -C "$repo_root" diff --name-only "$before" -- \
        launcher crates/horizon-release-sign packaging install.sh install.ps1 \
        .github/workflows/launcher.yml | head -1 || true)
    if [[ -z "$launcher_changed" ]]; then
        echo "no launcher files changed; not tagging a release"
    else
        latest_tag=$(git -C "$repo_root" tag -l 'launcher@*' | sort -V | tail -1)
        version="${latest_tag#launcher@}"
        if [[ -z "$version" ]]; then
            version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$repo_root/launcher/Cargo.toml" | head -1)
        fi
        IFS=. read -r major minor patch <<< "$version"
        next="$major.$minor.$((patch + 1))"
        tag="launcher@$next"
        while git -C "$repo_root" ls-remote --exit-code --tags origin "$tag" >/dev/null 2>&1; do
            patch=$((patch + 1))
            next="$major.$minor.$patch"
            tag="launcher@$next"
        done
        git -C "$repo_root" -c user.name="${GIT_AUTHOR_NAME:-openhands}" \
            -c user.email="${GIT_AUTHOR_EMAIL:-openhands@all-hands.dev}" \
            tag -a "$tag" -m "Horizon Offline Launcher $next (upstream sync)"
        git -C "$repo_root" push origin "$tag"
        echo "Tagged $tag"
        if command -v gh >/dev/null 2>&1; then
            repo=$(git -C "$repo_root" remote get-url origin | sed -E 's#.*github.com[/:]([^/]+/[^/.]+)(\.git)?#\1#')
            gh workflow run launcher.yml --repo "$repo" --ref "$tag" || true
        fi
    fi
fi

if [[ -n "$report" ]]; then
    TEST_RESULT="$test_result" python3 - "$report" "$upstream_commit" "$branch" "$changed_file" "$commit" "$push_result" "$tag" <<'PY'
import json, os, sys
report, commit, branch, changed, local, push, tag = sys.argv[1:8]
files = [line.strip() for line in open(changed) if line.strip()]
json.dump({"status": "synced", "upstream_commit": commit, "branch": branch,
           "conflicts": [], "changed": files, "test": os.environ["TEST_RESULT"],
           "commit": local, "push": push, "tag": tag}, open(report, "w"), indent=2)
open(report, "a").write("\n")
PY
fi
echo "synced upstream $upstream_commit into $commit${tag:+ as $tag}"
