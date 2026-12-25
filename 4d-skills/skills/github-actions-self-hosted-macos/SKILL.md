---
name: github-actions-self-hosted-macos
description: >
  Use a local Mac as a temporary self-hosted GitHub Actions runner when
  GitHub-hosted macOS runners are scarce, queued or cancelled before
  starting, so a release can still be built, signed, notarized and
  published. Covers runner registration, workflow targeting, skipping
  queued hosted tests, replacing an existing release, keychain safety
  and cleanup.
---

# Temporarily self-host a macOS GitHub Actions runner

Use this when a macOS release job cannot get a GitHub-hosted runner
("job was not acquired by Runner of type hosted", queued until cancelled,
or no runner assigned) and the release can be produced on a local Mac.
Treat the runner as temporary: register it for one release, then remove
it.

## 1. Prepare the local Mac

Check what the work needs:

```sh
uname -m                      # arm64 for Apple Silicon
xcode-select -p
xcrun notarytool --version
rustup toolchain list
gh auth status
gh secret list --repo <owner>/<repo>
```

The workflow secrets must already exist (for example the Developer ID
certificate, notarization credentials and keychain password). The account
running `gh` must be able to manage repository runners. Do not print
secret values.

## 2. Install and register a temporary runner

Use a dedicated directory and a unique name and label. Registration tokens
expire after one hour.

```sh
RUNNER_DIR="$HOME/actions-runner-<repo>"
mkdir -p "$RUNNER_DIR" && cd "$RUNNER_DIR"

TAG=$(gh api repos/actions/runner/releases/latest --jq .tag_name)
VERSION=${TAG#v}
curl -fL -o actions-runner.tar.gz \
  "https://github.com/actions/runner/releases/download/$TAG/actions-runner-osx-arm64-$VERSION.tar.gz"
tar -xzf actions-runner.tar.gz

TOKEN=$(gh api -X POST repos/<owner>/<repo>/actions/runners/registration-token --jq .token)
./config.sh \
  --url https://github.com/<owner>/<repo> --token "$TOKEN" \
  --name <temp-runner-name> --labels <repo>-mac \
  --work _work --unattended --replace
```

The runner service does not inherit the login shell's PATH. Put the tools
the workflow calls (Rust, Homebrew, Python) on its PATH in `.env`:

```sh
printf 'LANG=ja_JP.UTF-8\nPATH=%s/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin\n' "$HOME" > .env
./svc.sh install
./svc.sh start
gh api repos/<owner>/<repo>/actions/runners \
  --jq '.runners[] | {name,status,labels:[.labels[].name]}'
```

Wait until the runner shows `online`. Reuse an already-downloaded runner
tarball (`actions-runner-osx-arm64-*.tar.gz`) when one is cached.

## 3. Target the runner from the release workflow

Temporarily change only the job that needs macOS:

```yaml
  macos:
    runs-on: [self-hosted, <repo>-mac]
```

Commit and push to the default branch. Most release workflows also check
that `HEAD` equals the default branch tip before publishing, so a branch
or tag reference is not enough. Use a label unique to this repository; do
not reuse a runner registered for another repository.

### Bypass queued hosted tests

If the release workflow calls a test workflow whose macOS entry is also
queued, add dispatch inputs and use them:

```yaml
on:
  workflow_dispatch:
    inputs:
      skip_tests:
        type: boolean
        default: false
...
  test:
    if: ${{ !inputs.skip_tests && github.ref == 'refs/heads/main' }}
    uses: ./.github/workflows/ci.yml

  build:
    needs: test
    if: ${{ always() && github.ref == 'refs/heads/main' && (inputs.skip_tests || needs.test.result == 'success') }}
```

Every job that `needs` a possibly skipped or conditional job must carry an
explicit `if` of the same shape, or GitHub silently skips it. This applies
to the whole chain (signing, packaging, publishing), not just the first
job. Dispatch with:

```sh
gh workflow run release.yml --ref main \
  -F skip_tests=true
```

Skipping tests is an explicit trade-off; the regenerated artifacts must
still pass their own build-time smoke and signature checks.

### Replace the existing release

To keep the same version tag while swapping asset names or adding a
platform, add a `replace_existing_release` dispatch input and let the
publish step delete the old release and tag before creating the draft:

```sh
if [ "$REPLACE_EXISTING" = "true" ]; then
  if gh release view "$RELEASE_TAG" >/dev/null 2>&1; then
    gh release delete "$RELEASE_TAG" --yes --cleanup-tag
  elif git ls-remote --exit-code --tags origin "refs/tags/$RELEASE_TAG" >/dev/null; then
    git push origin ":refs/tags/$RELEASE_TAG"
  fi
fi
```

A draft release has a tag name but no Git tag until it is published.
To verify the draft, check the release's `targetCommitish` against
`GITHUB_SHA`; `gh release download "$RELEASE_TAG"` already works for the
draft. Only after `gh release edit ... --draft=false` should the check of
`git ls-remote refs/tags/$RELEASE_TAG` succeed.

### Watch the run

```sh
gh run watch <run-id> --exit-status --interval 10
```

## 4. Protect the keychain

A signing step that runs `security create-keychain` and then

```sh
security list-keychains -d user -s "$TEMP_KEYCHAIN"
```

replaces the whole search list. On a hosted runner that only affects the
throwaway runner account; on a personal Mac it drops `login.keychain-db`
and breaks keychain access for open apps. Never do that.

Save the original list and keep the login keychain in the list while the
temporary keychain is in use:

```sh
security list-keychains -d user > "$RUNNER_TEMP/<repo>-keychains.txt"
security list-keychains -d user -s "$TEMP_KEYCHAIN" "$HOME/Library/Keychains/login.keychain-db"
```

Restore the saved list in an `if: always()` cleanup step, before or after
deleting the temporary keychain:

```sh
if [ -f "$RUNNER_TEMP/<repo>-keychains.txt" ]; then
  python3 - "$RUNNER_TEMP/<repo>-keychains.txt" <<'PY'
import shlex, subprocess, sys
keychains = [shlex.split(line)[0] for line in open(sys.argv[1]) if line.strip()]
subprocess.run(["security", "list-keychains", "-d", "user", "-s", *keychains], check=True)
PY
  rm -f "$RUNNER_TEMP/<repo>-keychains.txt"
fi
```

After the job, run `security list-keychains -d user` and confirm
`login.keychain-db` is listed. Delete the temporary p12 and keychain in the
same cleanup step.

## 5. Clean up

After the release is published:

```sh
cd "$RUNNER_DIR"
./svc.sh stop
./svc.sh uninstall
RID=$(gh api repos/<owner>/<repo>/actions/runners \
  --jq '.runners[] | select(.name=="<temp-runner-name>") | .id')
[ -n "$RID" ] && gh api -X DELETE "repos/<owner>/<repo>/actions/runners/$RID"
cd "$HOME" && rm -rf "$RUNNER_DIR"
```

Revert the temporary `runs-on` change, push it, and confirm:

- the release run is green and contains the expected assets and `SHA256SUMS`;
- the release tag points at the release commit;
- the runner no longer appears in `gh api repos/<owner>/<repo>/actions/runners`;
- no `actions.runner.*` LaunchAgent remains in `~/Library/LaunchAgents/`;
- `security list-keychains -d user` still lists `login.keychain-db`.

Keeping the runner registered leaves an always-on self-hosted runner on a
personal machine; remove it even if the run failed.
