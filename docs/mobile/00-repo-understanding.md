# Mobile port: repository understanding

**Status:** Phase 0 source survey complete. A preliminary Rust workspace, shared crates, an asynchronous backend worker, image-loading foundation, and static Makepad shell have been scaffolded; UI integration, toolkit spike, and complete screens are still pending.
**Source snapshot:** working tree on `codex/publish-sizes-to-main` at the start of this port. This tree contains pre-existing modifications and untracked files under `apps/api` and `apps/web`; they are user work and were left untouched. Source descriptions below refer to the checked-out tree, not a clean commit.

## Scope and constraints

The target is a native Android app in Rust under `apps/mobile`, consuming the deployed FastAPI API at `https://api-fsociety.vercel.app/api/v1`. No WebView, browser, JavaScript runtime, HTML/CSS renderer, backend modification, or web modification is allowed. API base URL is a compile-time override. Product/catalogue information stays backend-owned. The requested app routes and store/auth/reality functionality are enumerated below. Admin screens/endpoints are excluded.

The checkout's current behavior is a **quote-only, unavailable-payment** state. It requests a merchandise quote, explains secure payment is unavailable, and does not place an order or take payment. Although this worktree currently contains order-related API files and routes, the web client does not call order endpoints. The native client must reproduce the web behavior and must not infer that the newer backend endpoints authorize completing purchases.

## Routes

| Route | Native destination / data |
|---|---|
| `/` | Home; new arrivals, DepthStackHero, Diwali section |
| `/shop` | Catalogue, URL filters/pagination, FilterRail, ProductGrid |
| `/product/:slug` | Product details, images, variants, related products |
| `/checkout` | Current bag and server merchandise quote; payment unavailable |
| `/sign-up` | Email/password registration then login |
| `/sign-in` | Email/password login |
| `/account` | Signed-in account overview |
| `/account/setup` | Read/write shipping profile |
| `/wishlist` | Locally persisted wishlist |
| `/privacy-policy` | Privacy policy |
| `/terms-of-service` | Terms of service |
| `/reality` | Reality landing page / domains |
| `/reality/topics` | Topic/domain list |
| `/reality/topics/:slug` | Topic detail and its concepts |
| `/reality/concepts` | Paginated/filterable concepts |
| `/reality/concepts/:slug` | Concept detail, sources and related concepts |
| `*` | Native not-found page |

`/admin/inventory` exists in the current web router but is explicitly out of scope. `sign-up/*` and `sign-in/*` are web router patterns; no additional nested auth pages were identified in the inspected page source.

## Component tree and shared UI

`Shell` wraps every route and composes `IntroShowreel`, falling-leaves and firefly fields, custom cursor, cart drawer, size-choice dialog, search modal, nav bar, route content, and footer. Route pages use shared `Button`, `Chip`, `StateMessage`, `FilterRail`, `ProductCard`, `ProductGrid`, `ProductSizePicker`, `DepthStackHero`, and Reality concept/source components. Home includes `DiwaliSaleSection`; product/card flows connect to cart and wishlist state. The shop query state is reflected in URL parameters. Checkout uses the cart and quote endpoint, not an order endpoint.

**Inventory discrepancy:** searched all `apps/web/src` TypeScript sources for mascot references and found no mascot components or implementation. The user brief calls for three mascot components and two interactive Reality mascots, but the source does not define their art, states, triggers, or motion. These cannot be ported faithfully without a source/reference. `CustomCursor` is present; its mobile equivalent is an allowed touch ripple/follower.

## State and persistence

| State | Web behavior / source | Native target |
|---|---|---|
| Customer session | `customerAuth.tsx`; JWT pair and expiry in `sessionStorage` key `fsociety.customer.session.v1`; refresh on 30-second expiry skew; logout revokes then clears | Keystore-backed secure token storage (per allowed deviation), one in-flight refresh, same expiry/revocation behavior |
| Cart | Zustand persist key `fsociety-cart`, version 1; item lines keyed by product UUID and optional `:SIZE`; merges quantity, validates sizes and variant availability; customer cart sync via API when signed in | Local durable app storage plus authenticated server sync matching `CartSync` semantics |
| Wishlist | Zustand persist key `fsociety-wishlist`; stores product snapshot (id, slug, name, price/currency, image, category); toggle/remove/has | Local app storage |
| Search | Zustand state only (`isOpen`); query input is local modal state, 300 ms debounce, results from product endpoint; not persisted | Ephemeral UI state |
| Shop filters | URL search parameters; category, `q`, min/max price, sort, page; defaults and validation in `shopFilters.ts` | Native route/query state with equivalent filters and pagination |
| Intro | `sessionStorage` key `fsociety-showreel-seen`; skipped when reduced motion is preferred | Once per app launch (allowed deviation) |
| Diwali countdown | Derived from campaign end date; 1-second interval only while active | Wall-clock-derived countdown, tick once/second only while screen active |

Cart line identity is product id plus size when selected. Apparel needs a size; invalid/inactive/out-of-stock variants open the size prompt. Totals use decimal price values represented as strings in the UI model. `CartSync` gets/replaces the authenticated server cart and reconciles local/server quantities; preserve its detailed merge/error behavior when implementing.

## API contract

Base URL: `https://api-fsociety.vercel.app/api/v1`; web override is `VITE_API_URL` in `src/lib/api.ts`. Native build setting requested by the brief is `FSOCIETY_API_URL`. Requests use JSON unless noted. Bearer authorization is `Authorization: Bearer <access_token>`. Registration minimum password length is 12 and maximum 128 per Pydantic schema. Web normalizes email using trim + lowercase before login/register.

### Client-used endpoints

| Method and path | Auth | Request / query | Response / behavior |
|---|---|---|---|
| `GET /products` | none | `page` (1..), `page_size` (1..100), `category`, `q` (2..100 chars if supplied), `min_price`, `max_price`, `sort` = `newest|price_asc|price_desc`; omitted defaults page=1, size=20, sort=newest | `{items: Product[], total, page, page_size}`; published products only |
| `GET /products/{slug}` | none | slug path | `Product`; 404 when missing/unpublished |
| `GET /products/categories` | none | none | `Category[]` |
| `GET /reality/topics` | none | none | `Domain[]` (`id,name,slug,description?`) |
| `GET /reality/concepts` | none | page, page_size, domain, difficulty, q; API defaults 1/20 and caps size at 100 | `{items: ConceptSummary[], total, page, page_size}`; published only |
| `GET /reality/concepts/{slug}` | none | slug path | `Concept` including domain, difficulty, evidence level, reading minutes, status, sections, tags, sources; 404 if unpublished/missing |
| `GET /reality/concepts/{slug}/related` | none | slug path | `ConceptRelation[]` with `relation_type` and concept summary |
| `POST /auth/register` | none | `{email,password}` (schema also accepts optional `display_name`) | 201 `User {id,email,display_name,roles}`; 409 duplicate; rate limit 3/min |
| `POST /auth/login` | none | `{email,password}` | `TokenOut {access_token,refresh_token,expires_in,token_type:"bearer"}`; 401 bad credentials; rate limit 5/min |
| `POST /auth/refresh` | none | `{refresh_token}` | Rotated `TokenOut`; 401 invalid/expired/revoked; rotation revokes old session |
| `GET /auth/me` | bearer | none | `User {id,email,display_name,roles}` |
| `POST /auth/logout` | bearer | no body | 204; revokes matching current session |
| `GET /account/profile` | bearer | none | `ShippingProfile`; 404 if not set |
| `PUT /account/profile` | bearer | `{phone_number,address_line_1,address_line_2,city,state_or_region,postal_code,country}`; address_line_2 nullable | Validated `ShippingProfile` response |
| `POST /cart/merchandise-quote` | none | `{items:[{product_id:UUID,quantity:1..99,size?:XS|S|M|L|XL|XXL|null}]}`; 1..50 lines | `{currency,items:[{product_id,name,quantity,size,unit_price,line_subtotal}],merchandise_subtotal}`; quote only, not an order/reservation |
| `GET /cart` | bearer | none | `{cart_id,updated_at,items:[{id,product_id,name,slug,category_slug,category_name,quantity,size,unit_price,currency,image_url,is_available}]}` |
| `PUT /cart` | bearer | `{items:[{product_id,quantity:1..99,size?}]}` up to 50 | Same `CustomerCart` output; replaces saved cart |
| `DELETE /cart` | bearer | none | 204; clears saved cart |

Related products use `GET /products?category=<slug>&page_size=5` then client-filter current id and keep first four. Intro requests `GET /products?page=1&page_size=4&sort=newest` while visible. Search uses product-list query and a 300 ms debounce. No client-used checkout/order/payment API exists. The current API source additionally exposes order routes from a pre-existing dirty tree; they are not part of the observed web-client contract and must not be called by this parity port.

### Core payload fields

- `Product`: `id,name,slug,description,price,currency,stock,status,category,images,variants`. Category is `{id,name,slug}`; image `{id,url,alt,position}`; variant `{id,size,sku,stock,active}`. Decimal price fields serialize as JSON numbers/decimal values; preserve exact decimal arithmetic in Rust.
- `Domain`: `{id,name,slug,description?}`.
- `ConceptSummary`: `{id,slug,title,summary,difficulty,evidence_level,estimated_reading_minutes,domain}`.
- Concept detail adds `status`, `sections:[{type,title,content}]`, `tags`, `sources`; source links are nested in `ConceptSource {section_type,source}`.
- `ShippingProfile`: phone number 7..32 chars matching `^[+0-9() .-]+$`; address1 3..200; address2 nullable max 200; city/state 1..100; postal 2..24; country 2..100.
- Auth token lifetimes are server-provided `expires_in`; server defaults currently configure 15-minute access and 30-day refresh tokens. Refresh token is request-body JSON, never a cookie.

### Error handling expectations to preserve

FastAPI validation errors use 422; missing resources 404; duplicate account 409; invalid credentials/token 401; throttling is route-limited. Client code currently retries by explicit UI action for query errors, and auth clears local session when refresh or authenticated bootstrap fails. Build the typed Rust API's error mapping from these actual responses and do not add endpoints.

## Design tokens and assets

| Token | Value |
|---|---|
| `color-void` | `#0b0b0e` |
| `color-panel` | `#17181c` |
| `color-paper` | `#edede8` |
| `color-steel` | `#9da3b4` |
| `color-signal` | `#ff2e43` |
| `color-signal-dim` | `#7a1420` |
| `--ease-out-soft` | `cubic-bezier(0.16, 1, 0.3, 1)` |
| Font roles | Clash Display (display), General Sans (body), JetBrains Mono (mono) |

`apps/web/index.html` loads Clash Display/General Sans from Fontshare and JetBrains Mono from Google Fonts. No local font files or license files were found in `apps/web/public`; source image assets there are logos/icons, `hero-model.png`, and `reality-hero.jpg`, plus the web manifest. Copy these into the mobile assets directory when implementing. Product images come from API URLs and need async decode and memory/disk caching. Font file/licensing acquisition is unresolved; do not silently redistribute downloaded font binaries.

## Animation inventory

Values below are source-defined. CSS-driven field/keyframe behavior is listed separately. `power3.out`, etc. name GSAP easings; these are not Motion spring parameters. Reduced-motion behavior is noted where the source checks it.

| Source / element | Trigger / driver | From → to / target | Timing / easing |
|---|---|---|---|
| `components/layout/IntroShowreel.tsx`: logo | mount when unseen and motion allowed | alpha 0, y 18, scale .96 → alpha 1, y 0, scale 1 | 0.8s at t=0; `power3.out` |
| Intro: rule | timeline | scaleX 0→1, left origin | 0.8s at .55s; `power2.inOut` |
| Intro: progress | timeline | scaleX 0→1 | 15s from t=0; linear |
| Intro: scenes 1/2/3 | timeline mount | alpha 0→1; first xPercent 3→0, others 0→0 | .75s at 1.2/5.1/9.1s; `power3.out` |
| Intro: scene image | timeline mount | scale 1.12→1; alternating xPercent +2/-2→0 | 4s beginning with scene; `power1.out` |
| Intro: scene exit | timeline | alpha 1→0, alternating xPercent 0→-2/+2 | .58s at scene start+3.2s; default GSAP easing |
| Intro: outro and overlay | timeline | outro alpha 0/scale .97→1; root alpha 1→0 | .85s at 12.5s `power3.out`; root .38s at 14.62s `power2.in`; total 15s |
| Intro dismissal | Esc, Skip | remove overlay immediately | mount-driven; once per session on web, once/app launch native |
| `components/hero/DepthStackHero.tsx`: text intro | mount unless reduced motion | alpha 0,y24→1,y0 | .9s `power3.out` |
| DepthStackHero: image intro | mount unless reduced motion | alpha 0,y40,scale .98→1,0,1 | 1s, delay .1s, `power3.out` |
| DepthStackHero: image float | coarse/touch device | y oscillates 0 to -6 | 3.2s, sine.inOut, yoyo, infinite; delay 1.1s |
| DepthStackHero: pointer parallax | mousemove within hero | image rotateY=px*6°, rotateX=-py*6°; text x=px*-12px | .6s/.8s, `power3.out`; leave returns to zero with same timing |
| `components/product/ProductCard.tsx`: card tilt | pointer move/leave (desktop) | rotateY=px*8°, rotateX=-py*8°→0 | .4s/.5s `power3.out` |
| `components/cursor/CustomCursor.tsx`: dot/ring | pointer move | x/y follows pointer | dot .1s; ring .35s; GSAP `power3`; interactive target adds active ring class |
| `components/ui/FireflyField.tsx` + `styles/global.css` | continuous CSS field; pause button | 18 points; individual x/y positions/drift, size 2–3px, glow 8–17px; alternate flight | duration 13–23s; negative delays in 1.4s increments; CSS ease-in-out alternate infinite; exact keyframe offsets in global.css |
| `components/ui/FallingLeavesField.tsx` | continuous field; reduced-motion aware | 12 leaves, size 9–19, speed .35–.85, wind -.2..+.25, sway .35.. .8, rotation speed -.9.. .9; maple/oak/ginkgo; four campaign colors, opacity .38 | driven by falling-leaves component; source gives ranges, not duration/easing |
| `components/cart/CartDrawer.tsx` | open/close | backdrop alpha; panel x 100%→0 and back | default backdrop transition; panel spring bounce 0 duration .35s; reduced motion .12s fade |
| `components/cart/SizeChoiceDialog.tsx` | pending size request | backdrop fade; dialog alpha 0,y12,scale .98→1; exit y8/.98 | spring bounce 0 duration .28s; reduced-motion .12s fade |
| `components/search/SearchModal.tsx` | search open/close | backdrop fade; modal y -16, alpha 0→1, y0 | spring bounce 0 duration .3s; reduced-motion .12s fade |
| `components/layout/NavBar.tsx` | mobile menu open/close | backdrop fade; sheet y -16, alpha 0→1, y0 | spring bounce 0 duration .3s; reduced-motion .12s fade |
| `components/ui/origin-dropdown.tsx` | menu open/close | chevron rotate 0↔180; menu alpha 0, scale .96, directional offset (8px)→1/0; exit scale .97 and 40% offset | spring token stiffness 380, damping 30, mass .5; reduced motion duration 0 |
| `components/ui/Button.tsx` | press/hover | scale .98 on tap, 1.01 hover | spring bounce 0 duration .3s; disabled when reduced-motion preference is on |
| `DiwaliSaleSection.tsx` / `diwaliCountdown.ts` | timer while campaign active | days/hours/minutes/seconds recomputed from wall clock | 1-second interval; stop at expiry; end `2026-11-08T00:00:00+05:30`; expired text remains |
| CSS `global.css`: generic controls | focus/hover/state | border/background, opacity/color/border | 180ms ease; sales CTA translateY hover -.5px over 240ms `--ease-out-soft` |

No scroll-driven motion or canvas mascot loop was found in the checked-in web source. Do not invent animation rows for the missing mascots. Record all native rows in `parity.md` as verified only after real-device observation; otherwise mark unverified.

## Files surveyed and missing prerequisites

The required top-level web/API/docs/readme source locations were inventoried. The mandatory `AI_IMPLEMENTATION_PROMPT.md` named by the brief is absent at repository root. No `cargo` or `rustc` executable is installed or on PATH; therefore no Android Rust build can run in the current environment. The currently visible Android tooling includes `adb`, but that alone is insufficient to compile or install an APK. The app toolkit decision cannot yet be evidence-based.

Additional current-tree discrepancies to resolve before claiming completion:

1. Mascot components/artwork/motion are absent from the web source despite being required by the brief.
2. Local font files and corresponding licenses are absent; web currently uses hosted font stylesheets.
3. The brief requests root `scripts/build-android.sh` but separately restricts writes to `apps/mobile` and `docs/mobile`. Follow the stricter write boundary unless the user changes it; a script could be placed inside `apps/mobile` meanwhile.
4. The root worktree contains pre-existing changes outside the allowed port paths. No files outside `apps/mobile` and `docs/mobile` have been modified by this port.
