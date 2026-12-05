# FSOCIETY Mobile

Native Android client written in Rust with Makepad. It calls the existing FastAPI service and does not embed a WebView, browser engine, JavaScript runtime, or HTML/CSS renderer.

## Requirements

- Rust stable 1.88 or later (`rustup`, `cargo`, `rustc`)
- Git
- Java 17 and Android SDK/NDK for APK builds
- An arm64 Android device for installation and runtime checks

## Build an APK

From the repository root, install Makepad's Android toolchain once:

```sh
cargo install --git https://github.com/makepad/makepad.git --rev 506ec05105b9adb08d1d21f9879df181b5244ea7 cargo-makepad
cargo makepad android --abi=aarch64 install-toolchain
```

Build and install a debug APK:

```sh
bash apps/mobile/scripts/build-android.sh debug
adb install -r apps/mobile/dist/fsociety-debug-arm64.apk
```

The release APK is built with `bash apps/mobile/scripts/build-android.sh release`. Both builds target arm64-v8a and write to `apps/mobile/dist/`.

## API and bag behavior

The default base URL is `https://api-fsociety.vercel.app/api/v1`. The API contract snapshot and response fixtures are documented in [api-contract.md](../../docs/mobile/api-contract.md). Sign-in and registration use the same customer API as the website, and Android stores session tokens in the Keystore. Shipping details are read from and saved to the shared account profile.

Product sizes follow the website category rule because the API returns product-level stock and no variants. Bag totals, bag items, and saved-product snapshots are currently stored on this device. The API has no cart or wishlist endpoints, so those items do not sync between the web and Android apps yet. Quote, checkout, and payment endpoints are also unavailable.

The bag's **Continue to Payment** action opens an explicit payment-status screen. It keeps the local bag subtotal clearly marked as unverified and disables payment until the deployed API can create server-priced orders and verify provider callbacks. The currently deployed OpenAPI document exposes no order or payment routes. Do not put payment credentials in this Android repository or APK.

When a backend payment integration is implemented, put merchant configuration in the **API project's Vercel Environment Variables** (for example, `UPI_VPA`, `RAZORPAY_KEY_ID`, `RAZORPAY_KEY_SECRET`, and `RAZORPAY_WEBHOOK_SECRET`, using the exact names the backend reads). A Razorpay Key ID is the public identifier; the Key Secret and webhook secret must remain server-side. Never paste those secrets into Rust code, GitHub, app assets, or an APK. The API must calculate the amount from current product data, create the provider order, verify the signed payment response/webhook, and only then mark an order paid.

## Implementation status

The source contains the Favicon-derived Android launcher icon, API-backed Home and Shop screens, uniform product cards, product details with a sticky add-to-bag bar, local bag and saved-product state, and API-backed Reality topics. Account sign-in, sign-up, and shipping profile editing use the website's customer API. The native firefly field drives irregular ambient glows and catalogue loading shimmers; Home and Shop titles briefly decrypt on entry, mascot boops show a heart burst, the logo has a five-tap easter egg, and Account gets a local-time greeting. This is not full website parity: search and a browsable wishlist are not implemented; cart and saved products remain device-local; payment is unavailable; haptics are not exposed by the current Makepad Android target; and the website mascots' gaze, blink, ear, and gear behaviors are not ported. Layout and animation still need Android device verification. See [the parity checklist](../../docs/mobile/parity.md).

## Validation

Run from the repository root:

```sh
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python apps/mobile/scripts/check-assets.py
cargo tree --workspace --target aarch64-linux-android
bash apps/mobile/scripts/build-android.sh debug
bash apps/mobile/scripts/build-android.sh release
```

On 2026-12-02, workspace tests passed (41 tests), `cargo check -p fsociety-mobile`, strict workspace Clippy, direct `rustfmt --check`, and Android launcher-resource validation passed. Cargo used the exact pinned Makepad source snapshot from a local cache because this machine could not fetch the git revision; the project manifest was restored afterward. The Windows TCP retry test helper now closes sockets gracefully. Android APK build, installed-device behavior, and visual runtime verification remain **unverified**. See [parity checklist](../../docs/mobile/parity.md), [baseline](../../docs/mobile/baseline.md), and [overnight report](../../docs/mobile/overnight-report.md).
