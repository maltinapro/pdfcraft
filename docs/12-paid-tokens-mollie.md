# Purchased Tokens (Mollie)

Purchased tokens (`pk_…`) are for productive use: higher limits (by plan), no "Entwurf" watermark, a lifetime that follows what was bought. The feature is **off** by default. Purchases are active only when **all** of `PAID_TOKENS_ENABLED=true`, `MOLLIE_API_KEY`, `PUBLIC_URL`, `MOLLIE_REDIRECT_URL` and at least one `PAID_PRICES` offer are set. If one is missing, the checkout, webhook, claim, offers and cancel endpoints answer `404` and the frontend shows no purchase page (purchased tokens are then rejected with `401`). Enable it when the product goes live.

PDFCraft stores the token (SHA-256 hash of the secret, plan, limit, end date) and, with it, the Mollie payment ID and payment date of every payment (for the [receipts](#receipts--33-ustdv)). No names, companies, e-mail addresses, account or card data; Mollie keeps the payments (and an empty customer object for subscriptions). After a token ran out it stays in Valkey for `PAID_TOKEN_RETENTION_DAYS` (default 365, so customers can renew it by its id) and is then deleted by Valkey itself.

> Status: implemented and tested against a local mock of the Mollie API (`backend/tools/mock_mollie.py`: checkout, webhook, claim, renewal, subscription, duplicates, receipts, refund, chargeback, withdrawal). It has **not** been tested against a live Mollie account; check it in Mollie's test mode (`test_…` key) first.

## Flow

```
Customer ── POST /v1/checkout {plan, days} ──> backend ── create payment ──> Mollie
         <── {checkoutUrl, order} ──────────────┘
Customer pays on Mollie ──> Mollie ── POST /v1/mollie/webhook (id=tr_…, unsigned) ──> backend
                                                    │ GET /payments/tr_… with MOLLIE_API_KEY
                                                    │ creates / extends the token in Valkey
Customer lands on MOLLIE_REDIRECT_URL?order=… ── GET /v1/tokens/claim?order=… ──> token (once)
```

1. `POST /v1/checkout` accepts only offers from `PAID_PRICES` (`plan:days=amount`, for example `starter:31=2.90`). It creates a Mollie payment with the metadata `plan`, `days`, `order` (a random secret for the claim), `vat_rate` (when receipts are configured) and optionally `token_id`, and returns Mollie's `checkoutUrl`. Redirect the customer there. The endpoint is public (no token) so that customers with an expired token can renew; put a rate limit in front of it (Ingress) if it is reachable from the internet.
2. Mollie calls `POST /v1/mollie/webhook` with only `id=tr_…`; there is **no signature**. The backend therefore never trusts the request itself: it fetches the payment from the Mollie API and acts only on `status=paid` and the metadata written by the checkout. Unknown payments and payments without PDFCraft metadata are ignored. Every payment is handled once; repeated calls are harmless. If handling fails the backend answers with an error and Mollie retries. The payment is marked as handled only when the work is done: the work finishes even if Mollie closes the connection, a call that arrives meanwhile gets `503 in_progress`, and after a crash or restart Mollie's next call (from two minutes later on) completes it. The time a payment adds is stored together with its ID, so it is never added twice. Only payments paid within the last 14 days change a token (the "handled" marker is kept for 30 days, so an old payment can never count twice, e.g. when someone repeats the call or Mollie calls again for a late refund). An older payment is answered with `200` and logged as `mollie_old_payment_ignored`; if it was really never applied (webhook unreachable for two weeks), create or extend the token by hand (see below).
3. The plain token exists only at this moment. It is kept for 24 hours under the `order` id (a slow bank transfer can take a while) and handed out by `GET /v1/tokens/claim?order=…`: once, and for ten more minutes after the first read (so a reload before the browser saved it does not lose the token), then never again (`{token, expiresAt, plan, limitPerMinute}`). Your success page (`MOLLIE_REDIRECT_URL`, Mollie sends the customer there; `?order=<id>` is appended) calls it and shows the token. The order id is the secret; do not log it.

## Renewal

`POST /v1/checkout` with `tokenId=<id>` (the id in `pk_<id>_<secret>`) creates a payment that **extends** that token by `days` once Mollie reports it as paid. The id must belong to an existing paid token (also an expired one still in retention). The id alone grants nothing; it can only be used to pay for the token. Without a successful payment nothing changes.

## Subscriptions

`POST /v1/checkout` with `"subscription": true` creates an empty Mollie customer and a *first* payment (`sequenceType=first`), which gives the mandate. After that payment is paid and the token is created, the backend creates a Mollie subscription that charges the same amount every `days` days, starting on the day the token's paid time ends (for a new token `days` days later; a renewed token first uses up the time it had left). The subscription metadata keeps the token id, plan, days and VAT rate (no customer data). Each paid `recurring` charge arrives at the webhook; the backend reads the token id from the subscription and extends the token by `days`, at least to **now + `days` + `PAID_GRACE_DAYS`** (default 3). A charge therefore never uses up time that is already paid, also for subscriptions created earlier whose charge date lies before the token's end, and the grace days do not add up. The grace period covers late payments and retries. If a charge fails, the token simply runs out after the grace period. Customers cancel in the frontend (**Buy a token** page, authenticated with their token) or via `POST /v1/subscription/cancel`; the backend then deletes the Mollie subscription (the id is kept in Valkey as `pdfcraft:mollie:sub-of:<token id>`, no customer data). The token stays valid until its end. You can also cancel in the Mollie dashboard.

PDFCraft remembers one subscription per token. The purchase page therefore offers no second one while one is running; the API does not prevent it. In that case the customer can cancel only the newer subscription with the token, and the older one has to be cancelled in the Mollie dashboard.

Plans and limits are server config (`PAID_PLANS=starter=30,business=100,pro=300`, invoices per minute), not part of the request.

## Pricing

Prices are pure configuration (`PAID_PRICES`, `PAID_PLANS`); no code change is needed to change them. Suggested offers (prices incl. VAT, EUR); start with Starter only and add Business with one more `PAID_PRICES` entry when needed:

| Offer | `PAID_PRICES` | Launch price | Later price |
| --- | --- | --- | --- |
| Starter, 31 days (one-off or subscription) | `starter:31=` | 2.90 | 4.90 |
| Starter, year (365 days) | `starter:365=` | 24.00 | 39.00 |
| Business, 31 days (100 documents/min, bulk up to 100 documents), for API/bulk use | `business:31=` | 9.90 | 14.90 |

**Browser vs. API/bulk:** Starter is meant for the browser (editor, preview, archive ZIP; the archive download splits into several ZIP files when it exceeds the plan's bulk size and waits for the rate limit between parts). Business is the plan for scripts and software integrations (higher limit, bulk up to 100 documents); sell it as an extra offer once there is demand. Very large customers (`pro`) get a token manually with `pdfcraft-backend tokens create --plan pro`.

There is no day pass: the free token covers trying it out, and Mollie's fees (a fixed amount plus a percentage) make very small one-off payments unattractive. The `pro` plan is defined in `PAID_PLANS` but not sold. A running subscription keeps the amount it was created with (the Mollie subscription holds it, see the terms, item 5); one-off renewals pay the price valid at that time, so raising the prices later does not affect existing subscribers. The subscription interval is sent to Mollie as `<days> days`. Mollie's API allows up to one year (`365 days`, per the `interval` field description of the official SDK), so the yearly offer also works as a subscription; longer terms would be rejected.

## Receipts (§ 33 UStDV)

Every paid payment (first purchase, renewal, subscription charge) has a small-amount invoice as a PDF, without user account, customer data or e-mail. PDFCraft renders it itself (`backend/src/receipt.rs`, `frontend/src/template/receipt.typ` on the shared `layout.typ`); it is not a document type of `/v1/documents`. API: [Receipts](09-api-reference.md#receipts).

**Switch it on:** purchases must be active, plus `RECEIPT_SELLER_NAME`, `RECEIPT_SELLER_STREET`, `RECEIPT_SELLER_CITY` and `RECEIPT_VAT_RATE` (optional `RECEIPT_SELLER_VAT_ID`, `RECEIPT_SELLER_TAX_NR`). Without them the feature is off, so another installation never issues receipts in someone else's name. In Kubernetes set them in `backend.env`.

**Content:** title "Rechnung" with "Kleinbetragsrechnung nach § 33 UStDV", the seller, the date of the payment in Germany (not the download date), the service ("1 × access to digitalrechnung.jetzt, plan, days"), the gross amount with VAT rate, net and VAT (taken out of the gross amount, rounded half up: 2.90 € → 0.46 €), "paid on … via Mollie" and the payment ID. No address field, payment request or QR code; neither the `order` secret nor the token. Payments of Mollie's test mode carry a "TEST" watermark. The language follows the UI (`lang=de|en`).

**Data:** the webhook records payment ID and date with the token before the token can be claimed or is extended. They are removed with the token (`PAID_TOKEN_RETENTION_DAYS` after it expired). For each download the backend fetches the payment from Mollie; amount, plan, days and VAT rate come from the payment and its metadata, so later price or rate changes do not alter old receipts (subscription charges use the subscription's metadata; a subscription created before this feature has no VAT rate, so the configured one applies). Mollie's answer can contain the payer's name and account (`details`); they are never read, stored, logged or printed. No receipt is stored or cached.

**Limits:** `status=paid`, PDFCraft payment, EUR, at most 250.00 €; refunded or charged back payments (`amountRefunded` / `amountChargedBack`, also partial) get no new receipt. Payments handled before this feature was deployed are not listed.

**Bookkeeping (outside the app):** PDFCraft keeps no copies. § 14b UStG requires a duplicate of every invoice for 8 years. Whether being able to reproduce it from Mollie's records is enough (as section 14b.1 of the UStAE allows for small-amount invoices from cash register systems) must be confirmed by the tax advisor; keep a Mollie export with payment ID, date, amount and description in any case. There is no operator command to re-create a receipt for a lost token.

**Confirm before switching it on:** regular VAT of 19 % (not § 19 UStG; VAT shown without being owed is owed under § 14c UStG); customers abroad (without customer data their country is unknown, so consider restricting the offer to Germany); duplicate and retention (above); the accounts for [refunds](#booking-refunds). The receipt is not the contract confirmation of § 312f BGB.

## Withdrawal (§ 356a BGB)

Consumers withdraw on `/vertrag-widerrufen/` or `/en/withdraw/` (link "Vertrag widerrufen" in the footer of every static page, on the purchase page, in the app menu and on the "More" page; Anubis lets both pages through). The app sends no e-mail and stores no name or contact data. **The full amount of the withdrawn payment is always refunded**, however much the token was used (no Wertersatz). It is on whenever `MOLLIE_API_KEY` is set, also after sales were switched off. API: [Withdrawals](09-api-reference.md#withdrawals).

**With the token** (normal case, automatic): the page fills in the stored token and lists its payments whose period still runs. The consumer picks one, enters the name and taps "Widerruf bestätigen". The backend then, in this order:

1. removes the time this payment paid for and that is not used yet from the token. What other payments paid for stays and moves forward; the grace days of a subscription charge go with the charge. A token without paid time left is blocked, but kept so the confirmation and receipts can still be fetched,
2. ends the Mollie subscription the payment belongs to. A subscription that belongs to another payment goes on; if it has not started yet, its first charge moves to the new end of the token, so that there is no gap,
3. refunds everything not yet returned at Mollie (with an idempotency key, so a payment is never refunded twice),
4. returns the confirmation of receipt with date and time, which the page downloads as PDF.

The steps also finish when the browser goes away in between. If a step fails (for example no Mollie balance, or a chargeback on the payment) the withdrawal stays **open** for the operator, and the page says that the refund is still outstanding. For a subscription charge paid before the paid time was recorded, `token` is left to the operator, because the time it added is unknown. The paid webhook ignores a withdrawn payment, so a late or repeated call cannot give the time back.

**Without the token** the consumer enters the payment ID (`tr_…`) or the token ID (`pk_<id>`) and the name. This is only recorded; an ID alone never refunds or blocks anything. The operator checks it (in Mollie, the description and metadata identify the payment) and refunds the full amount.

**Period:** 14 days after the day of payment in Germany, moved past weekends and public holidays (§ 193 BGB; holidays of single states count, in favor of the consumer). Every renewal and subscription charge starts a period of its own. Afterwards the automatic function refuses and points to hello@maltina.pro. Only payments recorded since the [receipts](#receipts--33-ustdv) feature are listed.

**Operator:**

```bash
pdfcraft-backend withdrawals list          # open withdrawals: time, id, what is left to do
pdfcraft-backend withdrawals done <id>     # after you handled it (refund in the Mollie dashboard)
```

`todo` is `manual` (withdrawal without token: check it, refund in Mollie, shorten or revoke the token with `tokens revoke`) or a list of `refund`, `token`, `subscription` (steps of an automatic withdrawal that failed). For `subscription`, look at the token's subscription in the Mollie dashboard: cancel it if the withdrawn payment belongs to it, otherwise set its start date to the end of the token (`tokens list`). `done` closes the record. Watch `pdfcraft_withdrawals_open` (alert `PDFCraftOpenWithdrawals`, [observability](13-observability.md)): a refund is due within 14 days (§ 357 BGB).

**Stored** (Valkey): per payment or token ID the time of receipt and the state. Open records are kept until done, closed ones for `PAID_TOKEN_RETENTION_DAYS` (at least 30). The name is only in the PDF, which is not stored.

### Decisions

Made on 29 Dec 2026 from the text of the law and general knowledge. They are working decisions, **not legal or tax advice**; a lawyer or tax advisor can still overrule them.

| Question | Decision | Why, and what risk remains |
| --- | --- | --- |
| Is a PDF download enough as confirmation of receipt? | Yes, we keep it: the PDF downloads by itself right after the withdrawal and its content also stays on the page. | A saved PDF is a durable medium. **Remaining risk:** § 356a (4) BGB says the confirmation is to be *sent* ("übermitteln"), and (2) expects the consumer to name a means of electronic communication. The app sends no e-mail by the owner's decision, so this is the point to ask a lawyer first. |
| May the name stay unstored? | Yes. The name is only printed into the confirmation. | The payment or token ID identifies the contract and the refund goes back to the original means of payment, so the name is not needed (data minimisation, Art. 5 GDPR). **Remaining risk:** the operator cannot prove later which name was given. |
| Is the token or payment ID enough to identify the contract? | Yes. Only the token triggers a refund; an ID alone is just recorded and checked by the operator. | There are no accounts, and whoever has the token can use the purchase. A refund to the original means of payment cannot be diverted. **Remaining risk:** someone who got hold of a token can end the contract. |
| Does a renewal or subscription charge start a new period? | Yes, 14 days after each payment. | A renewal is a new purchase. For the charges of a running subscription the law probably does not require it (compare CJEU C-565/22, on free trials that turn into a paid subscription); we grant it in favor of the consumer, and `widerruf.html` promises it. |
| How are refunds booked? | As a reduction of revenue and VAT in the month of the refund, see below. | The accounts depend on the chart of accounts in use; the tax advisor confirms them. |

#### Booking refunds

A withdrawal does not change the month of the sale. Book the refund as a reduction of revenue in the period in which it is paid back; the VAT is corrected in the same period (§ 17 UStG). Example for a refund of 2.90 € incl. 19 %:

| | Amount | SKR03 | SKR04 |
| --- | --- | --- | --- |
| Debit: revenue reductions 19 % (net) | 2.44 € | 8720 | 4720 |
| Debit: output VAT 19 % | 0.46 € | 1776 | 3806 |
| Credit: Mollie clearing account | 2.90 € | own account | own account |

Accounts 8720 / 4720 usually calculate the VAT themselves (automatic accounts): then book the gross amount only. Mollie's fees stay an expense and are not reduced. The voucher is Mollie's refund or settlement export with the payment ID; it refers to the original receipt through the same ID, so no name or address is needed. This applies to regular taxation only; under § 19 UStG there is no VAT to correct. Chargebacks are booked the same way, their fee as an expense.

## Frontend purchase page

`GET /v1/checkout/offers` (public) returns `{"enabled": false}` or `{enabled, currency, offers:[{plan, days, amount, limitPerMinute}]}`. The frontend (`#/buy`, link "Buy a token") appears only when `enabled` is true. It lists the offers (optionally as subscription), sends the customer to Mollie, and after the redirect (`MOLLIE_REDIRECT_URL?order=…`) polls `GET /v1/tokens/claim` until the webhook arrived. The token is shown once with "Copy" and "Save as file" and kept in the browser (`localStorage` `pdfcraft.paidToken`); it is used instead of the free token while valid. When receipts are configured the token card lists all payments ("Receipts") and offers the newest right after a purchase or renewal; a re-entered expired token still shows them. The page also shows plan, limit and end date (`GET /v1/token`, authenticated), renews the token (`tokenId` checkout), and cancels the subscription. The page is built around one token per browser: without a stored token it shows the offers and the card "Already bought a token?"; with a stored token it shows only the token and "Renew" (with the subscription option), and a collapsed section "Buy another plan or a new token" (a newly bought token replaces the stored one; it also holds the re-entry field). If the browser data was deleted, the saved token can be entered again in the card "Already bought a token?" (checked with `GET /v1/token`, then stored again; the token cannot be recovered if it was not saved). Set `MOLLIE_REDIRECT_URL` to the app URL (`https://<your-host>/app/`).

Users without a valid purchased token see a dismissible hint on the dashboard and in the editor ("Free version: PDFs carry the Draft watermark. Buy a token …") that links to `#/buy`; it is only shown when purchases are enabled (`FreeVersionHint.tsx`).

## Legal texts

`frontend/agb.html` (terms), `frontend/widerruf.html` (withdrawal policy with the model form) and the Mollie section of `frontend/datenschutz.html` belong to the shop; they are linked in the landing page footer and on the purchase page. The purchase page requires two checkboxes (accept terms; request immediate start and acknowledge the loss of the withdrawal right) and labels the buttons "Zahlungspflichtig kaufen/verlängern" (§ 312j BGB button solution). The terms (item 3) also describe the receipt, the privacy policy the stored payment IDs. The terms (items 3 and 6) and the purchase page state that no e-mail with the order confirmation or the token is sent: the token is shown once after payment and must be saved at once. The cancel button on the purchase page serves as the cancellation button (§ 312k BGB).

The texts point out that the payment provider Mollie B.V. is a European company based in Amsterdam (Netherlands, EU) and therefore subject to the GDPR; keep this statement in sync with the provider.

These texts are drafts based on common German templates and the facts in this repository, **not legal advice**. Before go-live have them reviewed and check in particular: the seller (maltina.pro UG (haftungsbeschränkt), Düsseldorf; Vorneweg only supports and hosts the cluster), the VAT ID still missing in the imprint, the VAT statement ("inkl. 19 % USt."), willingness to take part in consumer arbitration, the address for the withdrawal, and the order confirmation on a durable medium (§ 312f BGB; PDFCraft collects no e-mail address, so Mollie's payment receipt or an own confirmation must cover this). The electronic withdrawal function is described under [Withdrawal](#withdrawal--356a-bgb).

## Enable it (checklist)

1. Mollie dashboard (start with the test API key): enable the payment methods you want. Subscriptions need methods that support mandates (card, PayPal, SEPA direct debit).
2. Backend environment (Kubernetes: a Secret for the API key via `backend.mollieSecret`, the rest via `backend.env`):

   ```bash
   PAID_TOKENS_ENABLED=true
   MOLLIE_API_KEY=test_...
   PUBLIC_URL=https://<your-host>             # Mollie must reach <PUBLIC_URL>/v1/mollie/webhook
   MOLLIE_REDIRECT_URL=https://<your-host>/app/   # success page, calls the claim endpoint
   PAID_PRICES=starter:31=2.90,starter:365=24.00
   PAID_PLANS=starter=30,business=100,pro=300
   PAID_GRACE_DAYS=3
   # receipts (optional, see above)
   RECEIPT_SELLER_NAME="..."  RECEIPT_SELLER_STREET="..."  RECEIPT_SELLER_CITY="..."
   RECEIPT_VAT_RATE=19
   ```
3. Try it with a public URL (Mollie cannot call `localhost`; use a tunnel such as `cloudflared` or `ngrok` for `PUBLIC_URL`) and Mollie test payments. The mock cannot prove these points, so check them with a `test_…` key, on a separate installation if the live key is already in use:
   - buy a token: the webhook arrives and the token is shown,
   - renew it as a subscription while it still has time left: in the Mollie dashboard the first charge is dated on the day the token ends,
   - withdraw a one-off payment and a subscription payment: Mollie shows the full refund and the subscription as canceled, `withdrawals list` stays empty,
   - withdraw the same payment again: no second refund.
4. Switch to the live API key (`live_…`) and update the privacy policy/landing page text if needed.

## Test locally without Mollie

`backend/tools/mock_mollie.py` mimics the API pieces used here and calls the webhook like Mollie does:

```bash
python3 backend/tools/mock_mollie.py 9200 &
export VALKEY_URL=redis://localhost:6379 PAID_TOKENS_ENABLED=true MOLLIE_API_KEY=test_mock \
  MOLLIE_API_URL=http://127.0.0.1:9200/v2 PUBLIC_URL=http://127.0.0.1:3000 \
  MOLLIE_REDIRECT_URL=http://127.0.0.1:3000/app/ PAID_PRICES=starter:31=2.90
cd backend && cargo run
```

```bash
curl -s -XPOST localhost:3000/v1/checkout -H 'content-type: application/json' \
  -d '{"plan":"starter","days":31}'          # {"checkoutUrl": ".../tr_mock000001", "order": "…"}
curl -XPOST localhost:9200/pay/tr_mock000001   # "pays" and calls the webhook
curl 'localhost:3000/v1/tokens/claim?order=<order>'   # token; again within 10 minutes the same, then 404
# subscription: checkout with "subscription":true, pay it, then
curl -XPOST localhost:9200/renew/<subscription id>    # a recurring charge extends the token
# receipts: also export RECEIPT_SELLER_NAME/_STREET/_CITY and RECEIPT_VAT_RATE=19 before cargo run
TOKEN=pk_...   # the claimed token
curl localhost:3000/v1/receipts -H "x-api-key: $TOKEN"
curl -o receipt.pdf 'localhost:3000/v1/receipts/tr_mock000001?lang=en' -H "x-api-key: $TOKEN"
curl -XPOST localhost:9200/refund/tr_mock000001       # or /chargeback/...: the receipt is then refused
# withdrawal (use a payment that was not refunded above); open http://.../vertrag-widerrufen/ or:
curl localhost:3000/v1/withdrawals -H "x-api-key: $TOKEN"
curl -XPOST localhost:3000/v1/withdrawals -H "x-api-key: $TOKEN" -H 'content-type: application/json' \
  -d '{"paymentId":"tr_mock000001","name":"Erika Muster","lang":"de"}'
```

`MOLLIE_API_URL` may only point to a non-https URL on loopback.

### With Docker Compose (full flow in the browser)

The Compose profile `mock` starts `mock-mollie` next to the stack. It shares the backend's network namespace (plain http is only allowed on loopback, same trick as `mock-post`) and is exposed through the `edge` proxy under `/mock-mollie/`. `deploy/compose/mock-mollie.env` switches on the purchase flow with the mock:

```bash
docker compose --env-file deploy/compose/mock-mollie.env --profile mock up --build
```

1. Open http://localhost:8080/app/ and click "Buy a token" (the link only appears when Mollie is enabled).
2. Pick an offer, tick both consent boxes and buy. You land on the mock checkout (`http://localhost:8080/mock-mollie/checkout/<id>`); "Pay" calls the webhook like Mollie and redirects back to the app, which claims and shows the token.
3. For subscriptions tick the subscription box, pay, then press "Simulate renewal" on http://localhost:8080/mock-mollie/ (a recurring charge extends the token). Cancel in the buy page.
4. Download the receipt under "Receipts" (the env file sets a fictitious seller). "Refund" and "Chargeback" on http://localhost:8080/mock-mollie/ make the next download fail.
5. Withdraw on http://localhost:8080/vertrag-widerrufen/ (the token is filled in). The refund appears at the mock; `docker compose --env-file deploy/compose/mock-mollie.env --profile mock exec backend pdfcraft-backend withdrawals list` shows withdrawals without a token.

Prices come from `PAID_PRICES` in the env file; `PAID_PLANS` (rate limits) can be overridden the same way. Use `docker compose ... down -v` to reset Valkey.

## Without Mollie

Tokens can always be managed by hand: `pdfcraft-backend tokens create --plan starter --days 30`, `tokens extend <id> --days 30` ([Tokens and Rate Limiting](05-tokens-and-rate-limiting.md)).
