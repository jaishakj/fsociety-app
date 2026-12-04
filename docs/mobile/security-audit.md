# Mobile security review — 2026-12-04

This is a source-level review of the native app, its API client, the Android CI
workflow, and the currently deployed API schema. It is not a penetration test
or a device-side APK security scan.

## Fixed in this review

- The API client now requires HTTPS. HTTP is allowed only for loopback debug
  builds. Base URLs containing user credentials, query strings, or fragments
  are rejected, and redirects must stay on the configured origin.
- Successful API JSON responses are capped at 8 MiB. Error bodies are read
  with a 4 KiB cap; only a short JSON `detail` is shown, while HTML and other
  raw server bodies are replaced with a generic message.
- Product image URLs must use HTTPS and cannot name localhost or literal
  private IP addresses. Redirects are checked too, and response bytes are
  capped while streaming at 16 MiB rather than after buffering the whole file.
- The bag now opens a payment-status route. It labels the saved subtotal as
  unverified and keeps payment disabled until a server can price an order and
  verify the provider response.

## Existing controls verified

- Android session tokens use the `keyring` Android native store, whose
  implementation encrypts SharedPreferences with Android Keystore.
- Product images are loaded on background workers and cached in an app-private
  directory with memory and disk budgets.
- The Android workflow grants only `contents: read`; this repository has no
  payment secrets in the app source or build workflow.

## Still required before taking payment

- The deployed API schema currently has no order, payment, verification,
  webhook, or order-history routes. The native app must keep Pay disabled.
- Add provider keys only to the Vercel project that deploys the API, under
  **Project Settings → Environment Variables**. The exact variable names must
  match the backend implementation. A Razorpay Key Secret and webhook secret
  must stay server-side; neither belongs in this repository or an APK.
- The backend must create a trusted provider order from current server-side
  prices, verify payment signatures/webhooks, and persist the result before an
  order is shown as paid.
- This repository has no committed `Cargo.lock`, so CI currently resolves
  compatible dependency versions on each build. Add a lockfile and run a
  dependency advisory scan before a production release.
- The added payment layout and Makepad live UI still need a visual check on an
  Android device. Rust tests and the resource/ID checker do not render the UI.
