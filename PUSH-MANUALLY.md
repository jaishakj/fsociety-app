# Push this source to the official repository

This bundle is prepared for the currently empty `jaishakj/fsociety-app` repository.

1. Extract the project folder.
2. Open a terminal in the extracted `fsociety-app` directory.
3. Authenticate with GitHub CLI if needed: `gh auth login`.
4. Run:

```sh
git init -b main
git add -A
git commit -m "feat: scaffold native Rust Android app"
git remote add origin https://github.com/jaishakj/fsociety-app.git
git push -u origin main
```

Pushing the Android workflow should start the hosted Rust tests and arm64 debug/release APK builds. Download the `fsociety-android-arm64` Actions artifact if that build succeeds.

The bundle does not include an APK: this source has not compiled yet. Check `docs/mobile/01-toolkit-decision.md` and `docs/mobile/parity.md` before treating the toolkit or visual behavior as validated.
