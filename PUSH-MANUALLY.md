# Push the Android CI dependency fix

The initial project is already on `main` at `jaishakj/fsociety-app`. From this checkout, review the workflow and notes, then run:

```sh
git add .github/workflows/android.yml docs/mobile/01-toolkit-decision.md PUSH-MANUALLY.md
git commit -m "ci: install Makepad Linux build dependencies"
git push
```

The push should start the hosted Rust tests and arm64 debug/release APK builds. If the workflow succeeds, download the `fsociety-android-arm64` artifact from the Actions run.
