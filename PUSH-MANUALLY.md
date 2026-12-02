# Review and push the overnight branch manually

The local working branch is `codex/quality-overnight`, based on `6597a10`. The working tree contains verified and partial mobile slices. Nothing has been pushed, and `main` was not changed. Git could not create `.git/index.lock` in this environment, so review and commit the changes after Git metadata writes are available.

Review and commit the accumulated changes:

```powershell
git status --short --branch
git diff --check
git diff --stat
git add .github/workflows/android.yml Cargo.toml PUSH-MANUALLY.md README.md apps/mobile crates docs/mobile
git diff --cached --check
git diff --cached --stat
git commit -m "fix(mobile): persist saved state and improve navigation"
```

Then push the branch for the Android workflow and APK artifacts:

```powershell
git push -u origin codex/quality-overnight
```

The workflow should run formatting, Clippy, asset checks, unit tests, dependency audit, and arm64 debug/release APK builds. Download the `fsociety-android-arm64` artifact from a successful run, then install the debug APK:

```sh
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

The host-native checks passed, but GitHub Actions, Android builds, and device behavior are **unverified (needs device)**. Do not push this branch directly to `main` until the workflow and device checklist pass.
