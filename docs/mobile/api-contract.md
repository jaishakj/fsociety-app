# Deployed mobile API contract

Contract snapshot checked on 2026-12-04 against the public OpenAPI document at
[`https://api-fsociety.vercel.app/openapi.json`](https://api-fsociety.vercel.app/openapi.json)
(API version `0.1.0`). Base URL: `https://api-fsociety.vercel.app/api/v1`.
This table records routes observed in the deployed schema and used by the
native app. It does not include routes that exist only in an unpushed local
backend worktree.

| Client operation | Endpoint | Request | Response / result | Status |
| --- | --- | --- | --- | --- |
| `products` | `GET /products` | Query: `page`, `page_size`, `category`, `q`, `min_price`, `max_price`, `sort` | `ProductListOut`: `items`, `total`, `page`, `page_size`; each item is `ProductOut` | Exists; live fixture decodes |
| `product` | `GET /products/{slug}` | Path `slug` | One `ProductOut` | Exists |
| `categories` | `GET /products/categories` | None | `CategoryOut[]` | Exists |
| `topics` | `GET /reality/topics` | None | `DomainOut[]` | Exists |
| `concepts` | `GET /reality/concepts` | Query: `page`, `page_size`, `domain`, `difficulty`, `q` | `ConceptListOut` | Exists |
| `concept` | `GET /reality/concepts/{slug}` | Path `slug` | `ConceptOut` | Exists |
| `related_concepts` | `GET /reality/concepts/{slug}/related` | Path `slug` | `ConceptRelationOut[]` | Exists |
| `register` | `POST /auth/register` | `UserRegister` (`email`, password min 12 chars, optional `display_name`) | `UserOut` (201) | Exists; client only |
| `login` | `POST /auth/login` | `UserLogin` (`email`, `password`) | `TokenOut` | Exists; client only |
| `refresh` | `POST /auth/refresh` | `RefreshRequest` (`refresh_token`) | `TokenOut` | Exists; client only |
| `me` | `GET /auth/me` | Bearer token | `UserOut` | Exists; client only |
| `logout` | `POST /auth/logout` | Bearer token; no body | HTTP 204 | Exists; client only |
| `shipping_profile` | `GET /account/profile` | Bearer token | `ShippingProfileOut` | Exists; client only |
| `save_shipping_profile` | `PUT /account/profile` | `ShippingProfileInput` | `ShippingProfileOut` | Exists; client only |
| Former quote call | `POST /cart/merchandise-quote` | Formerly sent product IDs, quantities and sizes | No matching path in OpenAPI | Removed; bag subtotal is local |
| Former cart sync | `GET`, `PUT`, or `DELETE /cart` | Formerly expected a customer cart | No matching path in OpenAPI | Removed; bag stays on this device and does not sync with the web app |

The deployed schema also has no order creation, provider order, payment
verification, payment webhook, or order history endpoint. A local checkout
summary must not be treated as an accepted order or payable quote. The app's
payment status page keeps Pay disabled until these server routes are deployed
and the server can verify payment before recording an order as paid.

`ProductOut` requires `id`, `name`, `slug`, nullable `description`, string
`price`, `currency`, product-level `stock`, `status`, `category`, and `images`.
The live response does not contain `variants`. Apparel sizes therefore follow
the website category rule and the API's stock value is treated as product-level
stock. The fixture at `crates/api/src/fixtures/products-page-1.json` is a live
`GET /products?page=1&page_size=1` response and is decoded by a unit test.

The OpenAPI snapshot does not promise checkout, payment, cart persistence, or
per-size stock. The mobile app must not present its local subtotal as a server
quote or completed order.
