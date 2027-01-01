# 9. API Reference

See also: [Tokens and Rate Limiting](05-tokens-and-rate-limiting.md) for key management and error codes, and [Configuration](04-configuration.md) for server settings.

## OpenAPI specification

[`openapi.yaml`](openapi.yaml) (OpenAPI 3.1) describes `POST /v1/invoices`, `/v1/invoices/bulk`, `/v1/documents`, `/v1/documents/bulk`, `GET /v1/token`, `GET /v1/version`, the `X-Pdfcraft-Version` header, the two ways to send the token (`Authorization: Bearer <token>` or `X-API-Key`), `Retry-After` on `429`/`503` and the error envelope with its codes. The purchase, receipt, Mollie webhook, free-token and postage endpoints are not part of it yet. Use it to generate a client (for example with [OpenAPI Generator](https://openapi-generator.tech/)) or to try requests.

- **Interactive reference:** the frontend build publishes the spec as `/api/openapi.yaml` and renders it with a self-hosted Swagger UI at `/api/` (no external requests; with `docker compose up --build` at http://localhost:8080/api/, with `npm run dev` at http://localhost:5173/api/). "Try it out" sends the requests to the host that serves the page.
- **Quickstart:** `curl -X POST https://digitalrechnung.jetzt/v1/invoices -H 'Authorization: Bearer YOUR_TOKEN' -H 'content-type: application/json' --data @pdfcraft-config.json -o invoice.pdf` (examples below).
- **Generated from the code:** `openapi.yaml` is not written by hand. The paths, request and response schemas, field limits and the allowed values (fonts, units, tax rates, locales, profiles, document types) are generated from the Rust types and handlers (`utoipa` derives and `#[utoipa::path]`, assembled in `backend/src/openapi.rs`); the allowed values come from the constants of the validation. The introduction, the shared error responses and the request examples live in `backend/src/openapi_overlay.yaml`. After changing a field, limit or endpoint, regenerate the file with `cd backend && cargo test openapi_file_is_up_to_date` (rewrites `docs/openapi.yaml` locally) or `cargo run -- openapi > ../docs/openapi.yaml`, and commit it. CI fails (the same test, `CI` is set there) when the committed file is outdated, so nobody has to edit it manually.
- **Tested:** the request examples are posted through the validation and rendering code by `openapi_request_examples_are_accepted` (`backend/src/v1.rs`), `openapi_limits_match_the_validation` compares the length and item limits written into the schema attributes with the constants, and `openapi_lists_every_error_code` checks that every error code of the handlers is documented. CI also lints the file with Redocly (`npx @redocly/cli@2.78.0 lint docs/openapi.yaml --max-problems 0`, rules in `redocly.yaml`).

## Overview

| Endpoint | Auth | Purpose |
| --- | --- | --- |
| `GET /health` | none | Server status |
| `POST /v1/free-token` | Anubis pass | Issue a free token (used by the frontend), see [guide 11](11-free-token-and-anubis.md) |
| `POST /v1/checkout` | none | Starts a Mollie payment for an offer from `PAID_PRICES` (only with `PAID_TOKENS_ENABLED`), see [guide 12](12-paid-tokens-mollie.md) |
| `POST /v1/mollie/webhook` | none (payment is fetched from Mollie) | Creates/extends purchased tokens (only with `PAID_TOKENS_ENABLED`) |
| `GET /v1/tokens/claim` | order id | Hands out a purchased token once after payment |
| `GET /v1/checkout/offers` | none | Offers for the purchase page; `{"enabled": false}` when purchases are not configured |
| `GET /v1/version` | none | Version, git commit, Typst version and template hashes of the running backend, see [Version information](#version-information) |
| `GET /v1/token` | any token | Kind (`free`, `paid`, `service`), plan, limit, end date (`null` for service tokens) and `subscription` flag of the calling token |
| `POST /v1/subscription/cancel` | purchased token | Cancels the Mollie subscription of the token (stays valid until its end) |
| `GET /v1/receipts`, `GET /v1/receipts/{paymentId}` | purchased token (also expired) | Payments of the token and their receipts as PDF, see [Receipts](#receipts) |
| `GET /v1/withdrawals`, `POST /v1/withdrawals` | purchased token (also expired or blocked) | Withdrawal (§ 356a BGB) with automatic full refund, see [Withdrawals](#withdrawals) |
| `POST /v1/withdrawals/manual` | none | Withdrawal without a token: recorded for the operator, see [Withdrawals](#withdrawals) |
| `POST /v1/invoices` | token | One invoice → PDF |
| `POST /v1/invoices/bulk` | token | Many invoices → ZIP of PDFs |
| `POST /v1/documents/bulk` | token | Many documents of one type → ZIP of PDFs |
| `POST /v1/einvoices/parse` | token | Read a received e-invoice (ZUGFeRD / Factur-X PDF or CII / UBL XML) → normalized view + plausibility check, see [Reading e-invoices](#post-v1einvoicesparse) |
| `GET /v1/postage/products` | token | Deutsche Post products and prices (optional feature, see [guide 14](14-internetmarke-integration.md)) |
| `POST /v1/postage/stamps`, `/stamps/bulk` | token | Buy one or up to 25 stamps with the user's own Portokasse login (free tokens may use test stamps) |
| `POST /v1/postage/stamps/recover` | token | Fetch a paid but undelivered stamp again, no new charge |

## Version information

Every response of the backend (PDFs, ZIPs and errors) carries `X-Pdfcraft-Version: <release version>`. `GET /v1/version` needs no token, costs no rate-limit unit and answers

```json
{
  "version": "1.4.0",
  "commit": "5f3a9c1d2b7e4a60918c3d5e7f1a2b4c6d8e0f12",
  "typst": "0.15.1",
  "templateHash": "9b1e4c7a…",
  "templates": { "invoice": "4e7b0d3a…", "credit-note": "2c5f8b1e…", "offer": "6a9d2c5f…" }
}
```

`version` is the release tag of the image (build arg `APP_VERSION`, the crate version for local builds), `commit` the git SHA (`APP_COMMIT`, `unknown` for local builds). `templates` holds the SHA-256 of the complete Typst source (shared layout plus body) per document type, `templateHash` one hash over all of them, so a changed template is visible even if the version number is not bumped. A client that stores issued documents can keep this answer (or `X-Pdfcraft-Version` plus `templates.<type>`) with the input of each document as render snapshot. The same handler is also served at `GET /version` on the backend itself; the Helm ingress forwards only `/v1`. Browsers can read the header cross-origin (`Access-Control-Expose-Headers`).

## Deterministic PDF output

The same input rendered by the same PDFCraft build gives a **byte-identical PDF** (same SHA-256), also after a restart of the backend, at any time and in any order of requests. This lets a client that stores the hash of an issued PDF re-render it from its stored input during an audit and compare.

How it is achieved:

- The PDF creation and modification date (document info and XMP) come from the **document date** of the request (`invoice.date` or `document.date`), never from the clock; the time is always `00:00:00Z`.
- Typst derives the PDF document and instance ID (`/ID`, `xmpMM:DocumentID`/`InstanceID`) from the document content, so they are stable too.
- The Factur-X XMP post-processing and the e-invoice XML (`einvoice.rs`) contain no time stamps, random values or request counters; the XML file inside the PDF is only built from the input.
- Nothing is cached between requests (no rendered PDF, no template result), so a render never depends on earlier requests.

Test coverage: `pdf_output_is_identical_for_identical_input` and `pdf_output_is_identical_across_processes` (`backend/src/v1/tests.rs`, run by `cargo test` in CI) render an invoice (EN 16931 and XRechnung profile) and every other document type in every design, each with and without watermark and with a logo, three times in one process and in two freshly started processes, and compare the SHA-256 of every PDF. They also check that the dates equal the document date.

Limits of the guarantee (the result may change when any of these changes, so keep them with the render snapshot):

- **PDFCraft version and templates.** A new release can change the layout or the PDF structure. Store `X-Pdfcraft-Version` and `templates.<type>` from [`GET /v1/version`](#version-information) with each document and re-render with the same build (container image tag).
- **Typst, `typst-pdf` and other dependencies.** Upgrades change the PDF bytes even for unchanged templates; the version answer contains the Typst version.
- **Fonts.** The backend embeds its fonts and also loads the fonts installed on the system (the Docker image installs some). A different font set, for example another base image or a custom `settings.font` that resolves to a different installed font, changes the layout. Use the same image for re-rendering.
- **Input.** Every input value counts, including the logo, signature and stamp bytes, `settings.design`, the locale and the watermark (free tokens and `options.watermark = "draft"` add "Entwurf"/"Draft"). The date is required for every document type, so the output does not depend on "today".
- **Platform.** The test runs on one platform (CI, linux/amd64); identical output on other CPU architectures (e.g. arm64 images) is expected but not verified.

## `GET /health`

```json
{ "status": "ok" }
```

## `POST /v1/free-token`

Issues a free token (`pf_…`) to a browser that solved the Anubis challenge. No body. Response `200`: `{ "token", "expiresAt" (unix seconds), "limitPerMinute" }`. `403 challenge_required` without a valid Anubis cookie, `409 already_issued` if the cookie was already exchanged and its token was revoked or has expired (a repeated request with the same cookie otherwise returns the same token again), `503 free_token_disabled` if `ANUBIS_PUBLIC_KEY_HEX` is not set. Details: [Free Token and Anubis](11-free-token-and-anubis.md).

## Purchased tokens

`POST /v1/checkout`, `POST /v1/mollie/webhook` (called by Mollie) and `GET /v1/tokens/claim?order=…` (called by your success page) answer `404` unless purchases are enabled (`PAID_TOKENS_ENABLED=true` plus `MOLLIE_API_KEY`, `PUBLIC_URL`, `MOLLIE_REDIRECT_URL` and `PAID_PRICES`); `GET /v1/checkout/offers` then answers `{"enabled": false}` and `POST /v1/subscription/cancel` answers `404`.

`GET /v1/token` answers `{ kind, id, plan, limitPerMinute, bulkMax, expiresAt, subscription }` (`bulkMax` = documents per bulk request). `POST /v1/subscription/cancel` answers `{ "cancelled": true }`, `404 no_subscription` if none runs, `502 payment_upstream_error` if Mollie fails.

`POST /v1/checkout` takes `{ "plan", "days", "subscription"?, "tokenId"?, "locale"? }` and answers `200 { "checkoutUrl", "order" }`; redirect the customer to `checkoutUrl`. Errors: `400 unknown_offer` (not in `PAID_PRICES`), `400 unknown_token` (`tokenId` does not exist), `503 mollie_not_configured`, `502 payment_upstream_error`. Details: [Purchased Tokens (Mollie)](12-paid-tokens-mollie.md).

`GET /v1/checkout/offers` answers `{ enabled, currency, offers: [{ plan, days, amount, limitPerMinute }] }`, plus `vatRate` (percent, contained in the prices) when receipts are configured.

## Receipts

A small-amount invoice (§ 33 UStDV) for every payment of a purchased token: first purchase, renewal and subscription charge. Both endpoints take the purchased token, also after it expired (as long as it is retained, `PAID_TOKEN_RETENTION_DAYS`); such a token can do nothing else. They answer `404 not_found` unless receipts are configured (see [Configuration](04-configuration.md)).

`GET /v1/receipts` (no rate-limit cost) lists the payments, newest first:

```json
{ "receipts": [{ "paymentId": "tr_WDqYK6vllg", "paidAt": "2026-12-27T10:00:00+00:00", "date": "2026-12-27" }] }
```

`date` is the day of the payment in Germany.

`GET /v1/receipts/{paymentId}?lang=de|en` (default `de`, one rate-limit unit) returns the PDF with `Cache-Control: no-store`. The backend asks Mollie about the payment each time and renders the PDF; nothing is stored. The same payment and PDFCraft version give the same bytes.

| Error | Meaning |
| --- | --- |
| `401 unauthorized` | No or unknown token |
| `404 unknown_receipt` | Not a payment of this token (same answer for foreign and unknown ids) |
| `409 receipt_refunded` | The payment was refunded or charged back, also partly |
| `409 receipt_unavailable` | Not paid, not in EUR, more than 250.00 € or not a PDFCraft payment |
| `400 invalid_request` | `lang` is not `de` or `en` |
| `429`, `502 payment_upstream_error`, `503` | Rate limit, Mollie failed, backend busy or store unavailable |

## Withdrawals

Electronic withdrawal function of § 356a BGB, used by the pages `/vertrag-widerrufen/` and `/en/withdraw/`. All three endpoints answer `404 not_found` when no `MOLLIE_API_KEY` is set; they keep working when sales are switched off. They have rate limits of their own (20 requests per minute and token, 10 per minute for all requests without a token), so PDF generation cannot block a withdrawal. Behaviour and operator tasks: [guide 12](12-paid-tokens-mollie.md#withdrawal--356a-bgb).

`GET /v1/withdrawals` lists the payments of the token whose withdrawal period still runs, newest first. `until` is the last day of the period, `amount` / `currency` are `null` when Mollie cannot be reached, `withdrawn` is `null`, `refunded` or `open`:

```json
{ "payments": [{ "paymentId": "tr_WDqYK6vllg", "date": "2026-12-27", "until": "2027-01-11", "amount": "2.90", "currency": "EUR", "withdrawn": null }] }
```

`POST /v1/withdrawals` with `{ "paymentId": "tr_…", "name": "…", "lang": "de" | "en" }` withdraws one of them. `POST /v1/withdrawals/manual` with `{ "reference": "tr_… or pk_<id>", "name": "…", "lang": "de" | "en" }` only records it. Both answer the confirmation of receipt (`Cache-Control: no-store`):

```json
{
  "reference": "tr_WDqYK6vllg",
  "receivedAt": "2026-12-27T10:00:00Z",
  "receivedText": "27.12.2026, 11:00:00 Uhr (MEZ)",
  "status": "refunded",
  "statusText": "…",
  "declaration": "Hiermit widerrufe ich, …",
  "fileName": "widerruf-eingangsbestaetigung-tr_WDqYK6vllg.pdf",
  "pdf": "<base64>"
}
```

`status` is `refunded` or `open` (the operator has to finish it). `pdf` is `null` if the PDF could not be rendered; the texts are then the confirmation. Sending the same payment again only returns a confirmation again; nothing is refunded twice. The name is only written into the answer: it is not stored or logged.

| Error | Meaning |
| --- | --- |
| `400 invalid_name` | Name empty, longer than 200 characters, more than one line or containing a token |
| `400 invalid_reference` | Manual withdrawal: neither a payment id nor `pk_<id>` |
| `400 invalid_request` | Body is not the expected JSON |
| `401 unauthorized` | `GET`/`POST /v1/withdrawals`: no or unknown token |
| `404 unknown_payment` | Not a payment of this token (same answer for foreign and unknown ids) |
| `409 withdrawal_period_over` | The period is over; contact hello@maltina.pro |
| `429 rate_limited`, `429 withdrawal_limit` | Rate limit; too many open manual withdrawals (500) |
| `503` | Valkey unavailable |

## Postage stamps (Internetmarke)

`GET /v1/postage/products` and `POST /v1/postage/stamps` buy a Deutsche Post stamp with the user's own Portokasse login; the PNG is passed back via the optional `invoice.postage` / `document.postage` field (`{ "base64": "<PNG>" }`) of `/v1/invoices` and `/v1/documents`. Nothing is stored. Both answer `404 postage_disabled` while `INTERNETMARKE_ENABLED=false`. Details: [Internetmarke](14-internetmarke-integration.md).

API-only flow (no frontend):

```bash
# 1. list products (letter products with price in cents)
curl -H 'Authorization: Bearer <token>' http://localhost:3000/v1/postage/products
# 2. buy one stamp; the response contains "png" (base64)
curl -X POST http://localhost:3000/v1/postage/stamps -H 'Authorization: Bearer <token>' \
  -H 'content-type: application/json' \
  -d '{"productCode":1,"expectedPriceCents":95,"requestId":"<unique per purchase>",
       "credentials":{"username":"portokasse@example.com","password":"..."}}'
# 3. put the PNG into the document: "postage": {"base64": "<png>"}
```

`POST /v1/postage/stamps/bulk` buys up to 25 stamps with one login in one cart (all or nothing); the body is the same as above plus `"quantity": n`, the response has a `stamps` array (`png`, `voucherId`, ...). It costs `4 + quantity` rate-limit tokens (a single purchase costs 5).

With a free token and a configured test API (`INTERNETMARKE_SANDBOX_*`), the products response has `"sandbox": true` and `"loginRequired": false` and `credentials` may be omitted: you get a test stamp, nothing is charged (see [guide 14](14-internetmarke-integration.md)).

If a purchase answers `postage_download_failed` (the money was spent, the image could not be downloaded), `POST /v1/postage/stamps/recover` with `{ "shopOrderId": "<id from the error details>", "credentials": {...} }` returns the stamps again without buying anything (2 rate-limit tokens).

The document bulk endpoints (`/v1/invoices/bulk`, `/v1/documents/bulk`) accept `postage` per entry but never buy stamps: buy the stamps first and attach one to each entry. A stamp is valid for one letter only. The 2 MB request limit applies, so split large bulk requests with stamps into several calls.

## `POST /v1/invoices`

For external customers. The template lives on the server (the same `invoice.typ`, compiled into the binary), so clients send only invoice data. Input is validated and escaped by the server (`backend/src/invoice.rs`); all problems are returned together as `400 validation_error`.

**Authentication:** `Authorization: Bearer <key>` or `X-API-Key: <key>`. Missing or invalid: `401`. Over the limit: `429` with `Retry-After`. No key source configured: `503`.

**Body:** the same JSON as the config export (`settings` + `invoice`; extra fields such as `schemaVersion` and item `id` are ignored).

- Required: `settings.sender.{name,address,city}`, `invoice.{number,date,recipient.{name,address,city},items}`.
- Optional invoice dates: `serviceDate` or the pair `serviceDateFrom` / `serviceDateTo`; `dueDate` overrides the due date derived from `settings.paymentDays`. Omitting them preserves the previous defaults (service date = invoice date, due date = invoice date + payment term).
- Allowed values (fonts, locales, units, tax rates `19/7/0`, tax categories, VAT schemes, profiles `en16931`/`xrechnung`): see `frontend/packages/editor/src/lib/types.ts`.
- VAT treatment: see [VAT treatments](#vat-treatments-4-13b-19-ustg) below.
- Do **not** escape text yourself.
- The logo is `settings.logo.base64` (max 1 MB decoded).
- The optional handwritten signature is `settings.signature.base64` (PNG, JPEG, SVG or PDF recognised by content, max 300 KB decoded; invalid files give `400 validation_error` for `settings.signature`). It is printed below the closing text of every document type (letters: between closing and sender name). A PDF is converted to SVG (first page) and cropped to its visible content, because Typst cannot embed PDFs in PDF/A exports. It is an image, not a cryptographic signature.
- The footer is the free text `settings.footer` by default. With `settings.footerMode: "structured"` the footer is built from the sender data instead (the free text is ignored): contact (name, address, e-mail, phone), legal details (`legalForm`, `registeredOffice`, `registerCourt`, `registerNumber`, `managingDirectors`, optional `supervisoryBoardChair`) and bank and tax data (`bank.name`, IBAN, BIC, `taxNr`, `vatId`). All of these fields are optional (max 200 characters each), empty ones are left out; labels follow `settings.locale`. It is available in all three designs on every document type and fits the bottom margin; the text shrinks (down to 5.5 pt) when many long details are set, so keep the values short. PDFCraft does not check the legal content: which details are mandatory (§ 14 UStG, § 37a HGB, § 35a GmbHG, § 80 AktG) is up to the caller. Without `footerMode` (or `"free"`) the PDFs are byte-identical to before.

```bash
curl -X POST http://localhost:3000/v1/invoices \
  -H 'Authorization: Bearer <key>' -H 'content-type: application/json' \
  --data @pdfcraft-config.json -o invoice.pdf
```

Every `POST` endpoint (`/v1/invoices`, `/v1/invoices/bulk`, `/v1/documents`, `/v1/documents/bulk`) accepts an optional body field `"options": { "watermark": "draft" }`. It prints the diagonal "Entwurf" / "Draft" watermark (by document language) on every PDF of the request, for any token, so previews of unreleased documents cannot be mistaken for issued ones. Free tokens always keep the watermark, with or without the option. Other values give `400 invalid_request`; nothing is stored.

The browser preview adds `?zones=1` to single-document requests. This optional flag adds an `X-Pdfcraft-Zones` response header containing zone 3/4 rectangles as JSON (`zone`, one-based `page`, `x`, `y`, `w`, `h` in mm). The header is omitted without the flag; the browser positions zones 1/2 from the fixed DIN layout. Bulk endpoints are unchanged.

### VAT treatments (§§ 4, 6, 6a, 13b, 19 UStG)

| Case | Request | PDF | E-invoice (CII) |
| --- | --- | --- | --- |
| Regular VAT | item `taxCategory: "standard"` (default) with `taxRate` 19 or 7 | net, VAT per rate, gross | category `S` |
| Tax-exempt supply (§ 4 UStG) | item `taxCategory: "exempt"`, `taxRate` 0 (or omitted) | `settings.exemptionReason` below the totals | category `E`, `ExemptionReason` = `exemptionReason`, optional `ExemptionReasonCode` = `exemptionReasonCode` |
| Reverse charge (§ 13b UStG, e.g. construction services) | item `taxCategory: "reverse-charge"`, `taxRate` 0 (or omitted) | `settings.reverseChargeReason` below the totals, customer VAT ID in the reference line | category `AE`, `ExemptionReason` = `reverseChargeReason`, `ExemptionReasonCode` `VATEX-EU-AE`, seller and buyer VAT ID |
| Intra-community supply (§ 4 Nr. 1b with § 6a UStG) | item `taxCategory: "intra-community"`, `taxRate` 0 (or omitted); buyer in another EU member state (`recipient.country`) | `settings.intraCommunityReason` below the totals, buyer country line in the address, customer VAT ID in the reference line | category `K`, `ExemptionReason` = `intraCommunityReason`, `ExemptionReasonCode` `VATEX-EU-IC`, seller and buyer VAT ID, deliver-to address (the buyer's address, BG-13) and the actual delivery date |
| Export supply (§ 4 Nr. 1a with § 6 UStG) | item `taxCategory: "export"`, `taxRate` 0 (or omitted); buyer in a third country | `settings.exportReason` below the totals, buyer country line in the address | category `G`, `ExemptionReason` = `exportReason`, `ExemptionReasonCode` `VATEX-EU-G`, seller tax number or VAT ID |
| Small business (§ 19 UStG) | `settings.vatScheme: "small-business"` (whole document) | no VAT column, no VAT line, `settings.smallBusinessReason` below the totals | every line category `E`, `ExemptionReason` = `smallBusinessReason`, optional `ExemptionReasonCode` = `smallBusinessReasonCode` |

- **Scope:** `standard`, `exempt`, `reverse-charge`, `intra-community` and `export` are per line and can be mixed on one document; each category gets its own VAT breakdown in the XML. When a document mixes categories, the PDF shows the category letter next to each rate and a legend below the totals. `small-business` applies to the whole document and overrides every item's `taxRate`/`taxCategory`.
- **Older clients:** without `taxCategory` a `taxRate` of 0 means `exempt` and 19/7 mean `standard`, as before; invoices without the new fields render byte-identically. A contradicting combination (`standard` with 0 %, any other category with 19 or 7 %) is a `400 validation_error`.
- **Notes:** one text per category and document. Without the field the default follows `settings.locale`:

  | Field | German (`de-de`) | English (`en-de`) |
  | --- | --- | --- |
  | `exemptionReason` | `Steuerfrei nach § 4 UStG` | `VAT exempt under § 4 UStG` |
  | `reverseChargeReason` | `Steuerschuldnerschaft des Leistungsempfängers (§ 13b UStG)` (wording of § 14a Abs. 5 UStG) | `Reverse charge: the recipient is liable for the VAT (§ 13b UStG)` |
  | `intraCommunityReason` | `Steuerfreie innergemeinschaftliche Lieferung (§ 4 Nr. 1b i. V. m. § 6a UStG)` | `Tax-exempt intra-community supply (§ 4 No. 1b in conjunction with § 6a UStG)` |
  | `exportReason` | `Steuerfreie Ausfuhrlieferung (§ 4 Nr. 1a i. V. m. § 6 UStG)` | `Tax-exempt export supply (§ 4 No. 1a in conjunction with § 6 UStG)` |
  | `smallBusinessReason` | `Für diese Leistung gilt die Steuerbefreiung für Kleinunternehmer (§ 19 UStG).` (§ 34a Nr. 5 UStDV) | `This supply is exempt from VAT under the small business scheme (§ 19 UStG).` |

  The § 4 default is deliberately generic: name the exact provision (e.g. `Steuerfrei nach § 4 Nr. 14 UStG`); the editor warns while the generic text is used for exempt items. When the document language is switched in the editor, notes that are still a default are replaced by the default of the new language; edited notes stay. An explicitly empty `reverseChargeReason`, `intraCommunityReason` or `exportReason` (with an item of that category) or `smallBusinessReason` (under `small-business`) is a `400 validation_error`.
- **Reason codes (BT-121):** `settings.exemptionReasonCode` (for `exempt` lines) and `settings.smallBusinessReasonCode` (under `small-business`) are optional, one code per document, empty or omitted = no code. The value must be one of the `VATEX` codes of the CEF list that belong to category `E` (the enum in [`openapi.yaml`](openapi.yaml): `VATEX-EU-79-C`, `VATEX-EU-132` and `VATEX-EU-132-1A` to `-1Q`, `VATEX-EU-135-1…`, `VATEX-EU-143` and `-143-1A…`, `VATEX-EU-144`, `VATEX-EU-146-1E`, `VATEX-EU-148…`, `VATEX-EU-151…`, `VATEX-EU-153`, `VATEX-EU-159`, `VATEX-EU-309`); anything else is a `400 validation_error`, because the EN 16931 rule BR-CL-22 rejects codes outside the list. Codes that belong to other categories (`VATEX-EU-AE`, `-G`, `-IC`, `-O`, …) and national codes are not accepted. The XML writes the code **next to** the text, which stays required (BR-E-10 is satisfied by either, but the PDF needs the text anyway); reverse charge always writes `VATEX-EU-AE`, intra-community supplies `VATEX-EU-IC` and exports `VATEX-EU-G` (fixed, not configurable). There is **no code for § 19 UStG** in the list, so no default is set: the editor offers the same list for the small-business scheme and PDFCraft does not suggest one; pick one only on the advice of your tax adviser. The code is not printed in the PDF. The e-invoice viewer and `POST /v1/einvoices/parse` show a code found in a file.
- **Buyer country:** the optional `recipient.country` (ISO 3166-1 alpha-2, e.g. `NL`; empty or omitted = `DE`, upper-cased, other values are a `400 validation_error`) is the buyer's country in the e-invoice (BT-55) and is printed as a country line below the city when it is not `DE` (names for the EU member states, `CH`, `GB`, `NO` and `US`, otherwise the code). It is accepted for every document type except reports; documents without it render byte-identically.
- **Missing data:** reverse charge without the seller's or buyer's VAT ID (BR-AE-02) or an exempt line without a reason (BR-E-10) still renders the PDF, but attaches only `invoice-draft.xml` instead of a complete e-invoice. This is stricter than the wording of BR-AE-02 (seller: BT-31, BT-32 or BT-63; buyer: BT-48 or BT-47) on purpose: PDFCraft has no seller identifier/registration (BT-29/BT-30) and no buyer registration number (BT-47), so a seller with only a tax number fails BR-CO-26 anyway and the buyer can only be identified by the VAT ID. For cross-border reverse charge inside the EU (§ 13b Abs. 1 UStG) § 14a Abs. 1 UStG requires both VAT IDs on the invoice as well. An intra-community supply without the seller's or buyer's VAT ID (BR-IC-02), with a buyer country that is `DE` or not an EU member state (BR-IC-12) or without a reason (BR-IC-10), and an export without a reason (BR-G-10) or without the seller's tax number or VAT ID (BR-G-02), also gives `invoice-draft.xml`. For category `K` the XML carries the buyer's address as deliver-to address (BG-13, the XRechnung rules BR-DE-10/11 need city and postcode there) and the delivery date as actual delivery date (BR-IC-11); PDFCraft has no separate deliver-to address field, so a delivery to another place is not supported. Category `G` is not rejected for a buyer in the EU (the editor warns).
- **Credit notes** use the same fields and categories (amounts negative in the PDF, positive in the TypeCode 381 XML); the editor shows the same e-invoice hints as for invoices, except payment terms (and a missing IBAN, which only XRechnung requires). Offers and order confirmations show the same totals and notes; delivery notes, letters, dunning letters and reports are not affected.
- **Limitations:** no other categories (`Z` zero rated, `O` not subject to VAT, `L`, `M`; `Z` and `O` were evaluated and are left out until a concrete case needs them); master-data articles do not store the category (a 0 % article becomes `exempt`). PDFCraft does not check whether a treatment applies: whether § 4, § 13b or § 19 is applicable depends on the supply and both parties, not on the customer being a business. PDFCraft also does not check the conditions of § 6 and § 6a UStG (proof of export or delivery, valid VAT ID of the buyer, goods moving to another member state). The e-invoice checker and `POST /v1/einvoices/parse` check the rules BR-IC-02 and BR-G-02 on the file, but not BR-IC-11/12, because the parsed view has no deliver-to country or delivery date. The wording, the allow-list and which `VATEX` code fits which § 4 exemption have **not been reviewed by a tax professional** yet.

## `POST /v1/documents`

Credit note (Stornorechnung), offer, order confirmation, delivery note, letter, dunning letter (Mahnung) and report (tables). Same authentication, rate limit (one token per PDF), watermark rules and error format as `/v1/invoices`.

**Body:** `{ "type": "...", "settings": { ... }, "document": { ... } }`

| `type` | Required `document` fields | Notes |
| --- | --- | --- |
| `credit-note` | `number`, `date`, `recipient`, `items`, `reference` (cancelled invoice) | Quantities are shown negative automatically; optional `referenceDate`, `reason`, `closing`. With `settings.zugferd` the PDF carries an EN 16931 / XRechnung credit-note XML (TypeCode 381, positive amounts, reference to the cancelled invoice); recipient `vatId`, `email`, `buyerReference` are used for it |
| `offer` | `number`, `date`, `recipient`, `items` | Optional `validUntil`, `reference`, `intro`, `closing` |
| `order` | `number`, `date`, `recipient`, `items` | Optional `deliveryDate`, `reference`, `intro`, `closing` |
| `delivery-note` | `number`, `date`, `recipient`, `items` | No prices; optional `deliveryDate`, `reference`, `intro`, `closing` |
| `letter` | `date`, `recipient`, `subject`, `body` | Optional `reference`, `closing` (e.g. "Mit freundlichen Grüßen") |
| `dunning` | `number`, `date`, `recipient`, `dunningLevel`, `invoices`, `paymentDeadline` | Dunning letter, see below |
| `report` | `date`, `title`, `tables` | Tabular report, see below; no `recipient`, `number` or `items` |

`recipient` is `{ name, address, city }` (plus `vatId`, printed for reverse-charge credit notes), items are `{ description, quantity, unit, price, taxRate, taxCategory }` like in invoices, dates are `YYYY-MM-DD`. Only `settings.sender`, the logo, accent color, font, locale and footer (free text or structured, see below) are used (and `settings.bank` for the `dunning` payment block; the VAT fields `vatScheme`, `exemptionReason`, `reverseChargeReason`, `smallBusinessReason` for priced documents). Unknown `type` → `400 invalid_request`.

### Dunning letter (`dunning`)

References one or more open invoices and asks for payment until a new deadline. It is laid out in all three designs and in German or English (`settings.locale`) and has the payment block of the invoice (account, `Verwendungszweck` = the dunning `number`, EPC QR code with the total when `settings.bank.iban` is valid). The PDF carries no e-invoice XML. The dunning letter is available through the API only; the configurator has no tile or form for it, because dunning belongs to the calling accounting system (for example FediFinance).

| Field | Meaning |
| --- | --- |
| `dunningLevel` | `1` payment reminder (Zahlungserinnerung), `2` dunning letter (Mahnung), `3` final dunning letter (Letzte Mahnung); selects the title and the default text |
| `invoices` | 1 to 100 open invoices: `number`, `date`, `dueDate` (not before `date`) and the still open gross amount `openAmount` (> 0) |
| `fees` | optional, up to 20 lines `{ description, amount }` (e.g. dunning fee), amount ≥ 0 |
| `interest` | optional default interest (§ 288 BGB), either calculated by PDFCraft from the base rate (`debtor`) or passed by you (`rate`, `from`, `to`, `amount`); see below |
| `paymentDeadline` | new payment deadline, not before `date`; shown in the info block and in the payment text |
| `intro`, `closing` | optional; without `intro` a default text for the level is printed |

PDFCraft does not invent fees: the caller passes them. The total claim (sum of the open amounts, fees and interest, computed in cents) is printed and is the amount of the payment block and the QR code. Validation errors are reported with the path, e.g. `document.invoices[0].openAmount`.

#### Default interest from the base rate

With `interest.debtor` (`consumer`: base rate + 5 percentage points, § 288 Abs. 1 BGB; `business`: + 9 percentage points, § 288 Abs. 2 BGB) PDFCraft calculates the interest per invoice:

- The interest starts the day after the due date (or at `interest.from`) and ends on the document date (or at `interest.to`); both days count. Days are counted actual/365. Amounts are computed in whole cents and rounded half up per invoice.
- The period is **split by day at every change of the base rate** (1 January and 1 July). The PDF lists each part with its days, base rate and rate (`base + premium`), the principal and the amount, and prints the base rate (§ 247 BGB), the premium and a note that default interest is damages and not subject to VAT.
- The base rates are data, not code: `backend/src/data/base-rates.json` has `valid_from`, `valid_to`, `base_rate` (fraction, `0.0152` = 1.52 %) and `source_ref` for every period since 2002-01-01 (§ 247 BGB; taken from the Bundesbank table, the workflow `base-rate-check.yml` compares it weekly, and daily in the first week of January and July, with the Bundesbank series `BBIN1.M.DE.BBK.BBKBAS2.EUR.ME (SU0115)` via `backend/tools/check_base_rates.py`; it fails on a difference or when the table no longer covers today, and it is not a pull request check). The environment variable `BASE_RATES` adds or replaces half-years without a new build (see [Configuration](04-configuration.md)), and `interest.baseRate` (percent, e.g. `1.77`) replaces the table for one document. A period that is not covered by the table is a validation error, never a silently reused rate. Add every new half-year. For business debtors (`debtor: "business"`) the premium is 9 points; for obligations that arose before 2014-07-29 it was 8 points (§ 288 para. 2 BGB, old version), so a calculation that starts before that date is rejected and must be sent as manual interest.
- With `debtor` you must not send `rate` or `amount`.

Without `debtor` nothing is calculated: `rate` (percent per year), `from`, `to` and `amount` are required and printed as given.

#### Record for the books (GoBD)

PDFCraft is stateless and stores nothing, so the caller freezes the result:

- For calculated interest the PDF carries the attachment **`dunning-interest.json`** (schema `pdfcraft.dunning-interest/1`): document number and date, legal basis, debtor type, premium, day count, and per invoice the principal, the periods (`from`, `to`, `days`, base rate, rate, source of the rate) and the interest, plus the total. Keep the PDF (and the JSON) as the unchangeable document. The same input and the same base rate table give the same PDF byte for byte, but a later change of the table must never recalculate a document that was sent; to reprint it, send the stored values in the manual form (`rate`, `from`, `to`, `amount`).
- Default interest is damages and not subject to VAT. In your books it belongs on an interest income account without tax automatic (e.g. SKR03 2650 / SKR04 7100, check with your tax advisor), not into the invoice. If you show it in an e-invoice it is a line outside VAT, tax category `O` (outside the scope) or `E` (exempt), not a taxable line.
- Interest and fees are ancillary claims: keep them as their own open items, not as part of the original invoice. Partial payments are applied to costs first, then to interest, then to the principal (§ 367 BGB); the PDF says so, your accounting has to do it.

```json
{"type":"dunning","settings":{"sender":{"name":"Muster GmbH","address":"Musterstr. 1","city":"12345 Musterstadt"},"bank":{"iban":"DE89370400440532013000"}},
 "document":{"number":"M-2026-002","date":"2026-08-10","dunningLevel":2,"paymentDeadline":"2026-08-24",
  "recipient":{"name":"Kunde AG","address":"Kundenweg 5","city":"54321 Kundenstadt"},
  "invoices":[{"number":"R-2026-001","date":"2026-06-02","dueDate":"2026-06-16","openAmount":1000}],
  "fees":[{"description":"Mahngebühr","amount":5}],"interest":{"debtor":"business"}}}
```

```bash
curl -X POST http://localhost:3000/v1/documents \
  -H 'Authorization: ******' -H 'content-type: application/json' \
  -d '{"type":"letter","settings":{"sender":{"name":"Muster GmbH","address":"Musterstr. 1","city":"12345 Musterstadt"}},"document":{"date":"2026-11-03","recipient":{"name":"Kunde AG","address":"Kundenweg 5","city":"54321 Kundenstadt"},"subject":"Hallo","body":"Sehr geehrte Damen und Herren,\n\n...","closing":"Mit freundlichen Grüßen"}}' \
  -o letter.pdf
```

### Report (`report`)

A generic document for lists and evaluations: journal, trial balance (Summen- und Saldenliste), BWA, procedure documentation or the cover sheet of an audit export. It is laid out in all three designs and in German or English (`settings.locale`), carries no e-invoice XML and no postage stamp, needs no `recipient` and no `number`. Report PDFs have no DIN 5008 address field, fold or punch marks and no zone markers. The sender is printed in the page header, the page footer shows `title · period · Seite x von y` (`Page x of y` in English) next to the optional footer (`settings.footer`, or the structured footer with `settings.footerMode: "structured"`). The table header row is repeated on every page.

| Field | Meaning |
| --- | --- |
| `title` | required, the heading of the document |
| `period` | optional, for example `Januar bis Dezember 2026` |
| `meta` | optional, up to 12 lines `{ label, value }` (client, chart of accounts, …) shown below the title |
| `landscape` | optional, `true` prints on landscape A4 (default portrait) |
| `intro`, `closing` | optional free text before the first and after the last table |
| `tables` | 1 to 20 tables, see below |

A table is `{ title?, columns, rows | groups, total?, totalLabel? }`:

- `columns` (1 to 12): `{ label, type, align, width, decimals, sum }`. `type` is `text` (default), `number` or `amount`; numbers are formatted like in the other documents (`1.234,56`) and right-aligned, `align` overrides this. `decimals` (0 to 4; default 2 for `amount`, 0 for `number`) controls the digits of `number`/`amount` columns. `width` is a relative width from 1 to 100; without it the longest text column takes the remaining space. `sum: true` (number and amount columns only) sums the column.
- `rows`: each row is an array with one cell per column (a string in a `text` column, a number in the others, `null` for an empty cell). Use either `rows` or `groups`.
- `groups`: `{ title, rows, subtotal?, subtotalLabel? }`. The group title is a heading row; a subtotal row with the sums of all `sum` columns follows unless `subtotal` is `false`. The default label is `Zwischensumme <title>` / `Subtotal <title>`.
- `total` (default `true` when a column has `sum`) prints a total row of all rows; `totalLabel` overrides `Gesamt` / `Total`.

Sums are computed by PDFCraft in fixed point (4 decimals, rounded half away from zero per column), so printed sums always agree with the printed cells.

**Limits:** at most 20 tables, 12 columns and 12 meta lines, and **10 000 rows in total** over all tables (group headings and sum rows not counted), far beyond the 500 items of an invoice. The request body is limited to 2 MB, which wide rows reach first. A maximum report of 10 000 rows renders to a PDF of more than a hundred pages in a few seconds; send very large exports in several reports (for example one per month). Every report costs one rate-limit token.

```bash
curl -X POST http://localhost:3000/v1/documents \
  -H 'Authorization: ******' -H 'content-type: application/json' \
  -d '{"type":"report","settings":{"sender":{"name":"Muster GmbH","address":"Musterstr. 1","city":"12345 Musterstadt"}},"document":{"date":"2026-12-31","title":"Summen- und Saldenliste","period":"2026","tables":[{"columns":[{"label":"Konto"},{"label":"Soll","type":"amount","sum":true}],"rows":[["1000",1200.5],["1200",15000]]}]}}' \
  -o report.pdf
```

## `POST /v1/einvoices/parse`

Stateless reading of a **received** e-invoice with the same logic as the viewer in the app (`#/viewer`, `frontend/src/lib/einvoice/`, ported to `backend/src/einvoice_parse/`). The body is the file itself, not JSON:

- a **PDF** (ZUGFeRD / Factur-X / XRechnung PDF, up to 20 MB): the XML is read from the attachment (`factur-x.xml`, `zugferd-invoice.xml`, `xrechnung.xml`, otherwise the first `*.xml`); or
- an **XML** file (CII `CrossIndustryInvoice`, UBL `Invoice` / `CreditNote`, up to 5 MB).

The type is detected from the content, so `Content-Type` does not matter (use `application/pdf` or `application/xml`). Query parameters: `lang=de|en` (language of the check texts, default `en`) and `fileName` (echoed as `fileName` for XML uploads; for PDFs the name of the attachment is returned).

```bash
curl -X POST 'http://localhost:3000/v1/einvoices/parse?lang=de' \
  -H 'Authorization: ******' -H 'content-type: application/pdf' \
  --data-binary @rechnung.pdf
```

The response (`200`) is `{ "source": "pdf"|"xml", "fileName", "invoice", "checks", "notChecked" }`:

- `invoice`: normalized view model: `syntax` (`cii`/`ubl`), `typeCode`, `profile`, `number`, dates, `currency`, references, `seller`/`buyer`/`payee`, `notes`, `items`, document-level `adjustments`, `taxes` (breakdown), `totals`, `payments` (payment means), `paymentTerms` and `precedingInvoices`. Amounts are numbers, dates are ISO dates, fields the file does not state are missing or `null`.
- `checks`: the limited plausibility check (`id`, `title`, `status` = `ok`/`warning`/`error`/`skipped`, `findings`): mandatory fields, line and tax sums in cents, tax categories, IBAN checksum, dates, plus a native **selection** of EN 16931 business rules (`en16931-rules`: the mandatory fields of lines, VAT breakdowns, totals and document level allowances/charges (BR-12 to -16, BR-21 to -27, BR-31/32, BR-36/37, BR-45 to -48, BR-CO-04), the decimal places rules BR-DEC-01/05/09 to -14/16 to -20/23 (at most two decimals, read from the parsed number, so trailing zeros are tolerated), BR-61, BR-CO-9/18/25 and the category rules BR-S/Z/E/G/IC/AE/O-02), of the XRechnung rules (`xrechnung-rules`, only for the XRechnung profile: BR-DE-1 to -9, -14 to -17, -19, -26 to -28) and of the code lists (`code-lists`: currency, countries, invoice type, tax category, payment means, unit format). Every finding starts with the rule id. It never says "valid". `notChecked` lists what is **not** checked: the XML schema (XSD), the remaining Schematron rules of EN 16931 / XRechnung, unit codes beyond their format, PDF/A-3, XMP and PDF-vs-XML, signatures. This is not a replacement for the KoSIT validator or Mustang; use them for a full check.

Errors: `400 unsupported_file` (neither PDF nor XML), `400 invalid_xml`, `400 unsupported_einvoice` (other XML or ZUGFeRD 1.x), `400 no_xml_attachment`, `400 pdf_encrypted`, `400 pdf_unreadable`, `400 invalid_request` (empty body, bad `lang`), `413 invalid_request` (above 20 MB / 5 MB), plus the usual `401`/`429`/`503`. One call costs one rate-limit unit and a compile slot (the work is CPU bound, so it shares `MAX_CONCURRENT_COMPILES`).

**No data retention:** the file lives in memory while the request runs. Nothing is written to disk or Valkey, and only the outcome (token id, success, duration) is logged, never the content. The server sets no limit other than the sizes above, so a reverse proxy in front of `/v1/einvoices/parse` must allow 20 MB bodies (`deploy/compose/edge.conf`: `client_max_body_size 21m`; Traefik has no default limit).

Parity with the viewer is tested by shared golden files: `frontend/src/lib/einvoice/testdata/expected/*.json` is written by the TypeScript implementation (`cd frontend && npx vitest run golden -u` after an intended change) and the Rust tests (`cargo test einvoice_parse`) must produce the same view and check results (German and English) for every XML in `testdata/` (the E01 corpus plus UBL and plausibility cases). Change `check.ts`/`parse.ts` and the Rust port together.

## `POST /v1/documents/bulk`

Body `{ "type": "offer", "settings": {...}, "documents": [ {...}, ... ] }` (each entry as in `/v1/documents`). Returns a ZIP of PDFs, costs one rate-limit token per document and is capped by `BULK_MAX_INVOICES`. Any validation error rejects the whole request.

## `POST /v1/invoices/bulk`

Many invoices with shared settings → ZIP.

```bash
curl -X POST http://localhost:3000/v1/invoices/bulk \
  -H 'Authorization: Bearer <key>' -H 'content-type: application/json' \
  --data @bulk.json -o invoices.zip
```

`bulk.json`:

```json
{ "settings": { "...": "..." },
  "invoices": [ { "number": "...", "date": "2026-10-29", "recipient": { "...": "..." }, "items": [ "..." ] } ] }
```

The ZIP contains `invoice-<number>.pdf` per invoice. If one invoice fails, nothing is returned and the error names it (`invoices[3]: ...`). At most `BULK_MAX_BY_PLAN` invoices per request for the token's plan (default free 5, starter 25, business/pro 100, never above `BULK_MAX_INVOICES`), otherwise `400 invalid_request`; each costs one rate-limit token, so a bulk request also has to fit into the token's per-minute limit.
