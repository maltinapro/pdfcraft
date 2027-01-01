//! Purchased tokens via Mollie (feature flag `PAID_TOKENS_ENABLED`, off by default).
//!
//! * `POST /v1/checkout` creates a Mollie payment for an offer from `PAID_PRICES` and
//!   returns its `checkoutUrl`. The payment `metadata` carries `plan`, `days`, `order`
//!   (a random secret of the buyer) and optionally `token_id` (renewal) and
//!   `subscription`.
//! * Mollie calls `POST /v1/mollie/webhook` with only a payment id (`id=tr_…`) and no
//!   signature. The backend therefore fetches the payment from the Mollie API with
//!   `MOLLIE_API_KEY` and trusts only that answer. A paid payment creates a token, or
//!   extends the token named in `token_id`.
//! * Subscriptions: the first payment (`sequenceType=first`, with a Mollie customer)
//!   creates the mandate; once it is paid, the backend creates the subscription. Its
//!   metadata remembers the token id, so every later `recurring` payment extends
//!   the token by the interval, at least to now + the interval + `PAID_GRACE_DAYS`.
//! * The new plain token is handed over (once, plus a ten minute grace period) through `GET /v1/tokens/claim?order=…`.
//!
//! Besides the token (hashed), its plan and its end date, PDFCraft stores only the ids and dates
//! of the token's payments (for the receipts, see `receipt.rs`); no customer, company or other
//! payment data (Mollie keeps the payment and the customer).

use crate::config;
use crate::store::{self, Client, Kind};
use crate::ApiError;
use axum::{
    body::Bytes,
    extract::{rejection::JsonRejection, Extension, Json, Query},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{sync::OnceLock, time::Duration};

const CLAIM_PREFIX: &str = "pdfcraft:claim:";
/// Copy of a collected claim, readable again for a few minutes (page reloaded or storage failed before the token was saved).
const CLAIMED_PREFIX: &str = "pdfcraft:claimed:";
/// How long a new token waits to be collected (e.g. a slow bank transfer, the customer returns later).
const CLAIM_WAIT_SECS: u64 = 24 * 3600;
const CLAIM_GRACE_SECS: u64 = 600;
const PAYMENT_PREFIX: &str = "pdfcraft:mollie:payment:";
const TOKEN_PREFIX: &str = "pdfcraft:mollie:token:";
const SUBSCRIBED_PREFIX: &str = "pdfcraft:mollie:subscribed:";
const SUBSCRIPTION_OF_PREFIX: &str = "pdfcraft:mollie:sub-of:";
pub(crate) const PRODUCT: &str = "pdfcraft-token";
const DAY: u64 = 86_400;
/// How long a payment is remembered as handled.
const HANDLED_SECS: u64 = 30 * DAY;
/// A payment still being handled after this time was interrupted (e.g. a restart), and Mollie's next
/// call handles it again. Longer than all calls to Mollie together may take.
const HANDLING_SECS: u64 = 120;
/// Only payments this fresh change a token. The webhook needs no login and Mollie calls it again for
/// refunds and chargebacks, so this must stay below `HANDLED_SECS`, or an old payment would count
/// twice. Mollie retries a failed call for about a day.
const APPLY_WINDOW_SECS: i64 = 14 * DAY as i64;

fn disabled() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "not_found",
        "purchases are not enabled",
    )
}

fn ensure_enabled() -> Result<(), ApiError> {
    config::get()
        .mollie_enabled()
        .then_some(())
        .ok_or_else(disabled)
}

fn store_unavailable() -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "store_unavailable",
        "token store is not reachable",
    )
}

fn bad(details: &str) -> ApiError {
    ApiError::new(StatusCode::UNPROCESSABLE_ENTITY, "invalid_payment", details)
}

pub(crate) fn upstream(details: &str) -> ApiError {
    ApiError::new(StatusCode::BAD_GATEWAY, "payment_upstream_error", details)
}

fn not_configured(what: &str) -> ApiError {
    ApiError::new(
        StatusCode::SERVICE_UNAVAILABLE,
        "mollie_not_configured",
        format!("{what} is not set"),
    )
}

pub(crate) fn str_at<'a>(v: &'a Value, path: &[&str]) -> Option<&'a str> {
    path.iter().try_fold(v, |acc, k| acc.get(*k))?.as_str()
}

/// Mollie returns metadata as sent; numbers may come back as numbers or strings.
pub(crate) fn days_at(v: &Value, path: &[&str]) -> Option<u64> {
    let value = path.iter().try_fold(v, |acc, k| acc.get(*k))?;
    value
        .as_u64()
        .or_else(|| value.as_str()?.parse().ok())
        .filter(|d| (1..=366).contains(d))
}

/// `YYYY-MM-DD` (UTC) of a Unix timestamp.
fn ymd(ts: u64) -> String {
    let z = (ts / DAY) as i64 + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Mollie ids (`cst_…`, `sub_…`) go into URL paths, so only plain characters are allowed.
pub(crate) fn valid_ref(id: &str) -> bool {
    (1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

pub(crate) fn valid_payment_id(id: &str) -> bool {
    id.strip_prefix("tr_").is_some_and(|rest| {
        (1..=60).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_alphanumeric())
    })
}

/// The webhook body is `id=tr_…` (form encoded).
fn payment_id(body: &[u8]) -> Option<String> {
    let body = std::str::from_utf8(body).ok()?;
    let id = body.split('&').find_map(|pair| pair.strip_prefix("id="))?;
    valid_payment_id(id).then(|| id.to_string())
}

static HTTP: OnceLock<reqwest::Client> = OnceLock::new();

/// Calls the Mollie API; returns the status and the JSON body (`Null` if it has none).
pub(crate) async fn call(
    method: Method,
    path: &str,
    body: Option<Value>,
    idempotency: Option<&str>,
) -> Result<(StatusCode, Value), ApiError> {
    let cfg = config::get();
    let key = cfg
        .mollie_api_key
        .as_deref()
        .ok_or_else(|| not_configured("MOLLIE_API_KEY"))?;
    if !cfg.mollie_api_url.starts_with("https://")
        && !crate::internetmarke::is_loopback(&cfg.mollie_api_url)
    {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "mollie_not_configured",
            "MOLLIE_API_URL must use https",
        ));
    }
    let http = HTTP.get_or_init(|| {
        reqwest::Client::builder()
            .timeout(Duration::from_secs(15))
            .connect_timeout(Duration::from_secs(8))
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("pdfcraft/", env!("CARGO_PKG_VERSION")))
            .build()
            .expect("HTTP client")
    });
    let mut request = http
        .request(method, format!("{}{path}", cfg.mollie_api_url))
        .bearer_auth(key);
    if let Some(key) = idempotency {
        request = request.header("Idempotency-Key", key);
    }
    if let Some(body) = body {
        request = request.json(&body);
    }
    let response = request.send().await.map_err(|e| {
        tracing::warn!(
            event = "mollie_upstream",
            reason = if e.is_timeout() {
                "timeout"
            } else {
                "request failed"
            }
        );
        upstream("Mollie is not reachable")
    })?;
    let status = response.status();
    let json = response.json::<Value>().await.unwrap_or(Value::Null);
    Ok((status, json))
}

/// Like `call`, but every answer except 2xx is an error.
pub(crate) async fn call_ok(
    method: Method,
    path: &str,
    body: Option<Value>,
    idempotency: Option<&str>,
) -> Result<Value, ApiError> {
    let (status, json) = call(method, path, body, idempotency).await?;
    if status.is_success() {
        return Ok(json);
    }
    tracing::warn!(
        event = "mollie_error",
        status = status.as_u16(),
        detail = str_at(&json, &["detail"]).unwrap_or("")
    );
    Err(upstream("Mollie rejected the request"))
}

// ---------------------------------------------------------------- checkout

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CheckoutRequest {
    plan: String,
    days: u64,
    #[serde(default)]
    subscription: bool,
    /// Renewal: id of an existing purchased token
    token_id: Option<String>,
    /// `de` or `en`: language of Mollie's checkout page (default: Mollie decides)
    locale: Option<String>,
}

fn redirect_url(base: &str, order: &str) -> Result<String, ApiError> {
    let mut url =
        reqwest::Url::parse(base).map_err(|_| not_configured("a valid MOLLIE_REDIRECT_URL"))?;
    url.query_pairs_mut().append_pair("order", order);
    Ok(url.into())
}

/// `POST /v1/checkout`: `{plan, days, subscription?, tokenId?, locale?}` -> `{checkoutUrl, order}`
pub async fn checkout(
    payload: Result<Json<CheckoutRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    ensure_enabled()?;
    let cfg = config::get();
    let Json(req) =
        payload.map_err(|e| ApiError::new(e.status(), "invalid_request", e.body_text()))?;
    let plan = req.plan.trim().to_ascii_lowercase();
    let price = cfg.price(&plan, req.days).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "unknown_offer",
            "no offer for this plan and number of days",
        )
    })?;
    let public = cfg
        .public_url
        .as_deref()
        .ok_or_else(|| not_configured("PUBLIC_URL"))?;
    let success = cfg
        .mollie_redirect_url
        .as_deref()
        .ok_or_else(|| not_configured("MOLLIE_REDIRECT_URL"))?;

    if let Some(id) = &req.token_id {
        if !store::paid_token_exists(id)
            .await
            .map_err(|_| store_unavailable())?
        {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "unknown_token",
                "tokenId is unknown or past its retention period",
            ));
        }
    }
    let locale = match req.locale.as_deref() {
        None => None,
        Some("de") => Some("de_DE"),
        Some("en") => Some("en_GB"),
        Some(_) => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "locale must be `de` or `en`",
            ))
        }
    };

    let order = store::random_hex(16);
    let mut metadata =
        json!({ "product": PRODUCT, "plan": plan, "days": req.days, "order": order });
    if let Some(seller) = &cfg.receipt {
        // Kept with the payment, so a later rate change does not alter old receipts
        metadata["vat_rate"] = json!(seller.vat_rate);
    }
    if let Some(id) = &req.token_id {
        metadata["token_id"] = json!(id);
    }
    metadata["subscription"] = json!(req.subscription);

    let mut payment = json!({
        "amount": { "currency": cfg.paid_currency, "value": price.amount },
        "description": format!("digitalrechnung.jetzt {plan}, {} days", req.days),
        "redirectUrl": redirect_url(success, &order)?,
        "webhookUrl": format!("{public}/v1/mollie/webhook"),
        "metadata": metadata,
    });
    if let Some(locale) = locale {
        payment["locale"] = json!(locale);
    }
    if req.subscription {
        // A first payment creates the mandate for the later charges; the customer stays empty
        let customer = call_ok(Method::POST, "/customers", Some(json!({})), None).await?;
        let customer_id =
            str_at(&customer, &["id"]).ok_or_else(|| upstream("Mollie returned no customer"))?;
        payment["sequenceType"] = json!("first");
        payment["customerId"] = json!(customer_id);
    }

    let created = call_ok(
        Method::POST,
        "/payments",
        Some(payment),
        Some(&format!("pdfcraft-order-{order}")),
    )
    .await?;
    let url = str_at(&created, &["_links", "checkout", "href"])
        .ok_or_else(|| upstream("Mollie returned no checkout link"))?;
    tracing::info!(event = "checkout_created", token_plan = %plan, days = req.days, subscription = req.subscription, renewal = req.token_id.is_some());
    Ok((
        StatusCode::OK,
        [("cache-control", "no-store")],
        Json(json!({ "checkoutUrl": url, "order": order })),
    )
        .into_response())
}

/// `GET /v1/checkout/offers`: what the frontend may sell; `{"enabled": false}` while purchases are off.
pub async fn offers() -> Response {
    let cfg = config::get();
    let body = if cfg.mollie_enabled() {
        let offers: Vec<Value> = cfg
            .paid_prices
            .iter()
            .filter_map(|p| {
                let limit = cfg.plan_limit(&p.plan)?;
                Some(json!({ "plan": p.plan, "days": p.days, "amount": p.amount, "limitPerMinute": limit }))
            })
            .collect();
        let mut body = json!({ "enabled": !offers.is_empty(), "currency": cfg.paid_currency, "offers": offers });
        // Present = receipts are offered (and the prices include this VAT rate)
        if let Some(seller) = &cfg.receipt {
            body["vatRate"] = json!(seller.vat_rate);
        }
        body
    } else {
        json!({ "enabled": false })
    };
    ([("cache-control", "no-store")], Json(body)).into_response()
}

// ------------------------------------------------------------------ webhook

fn interrupted() -> ApiError {
    ApiError::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        "internal_error",
        "the payment could not be handled",
    )
}

/// Runs `work` once per `marker`, even if Mollie calls the webhook repeatedly. After an error or an
/// interruption Mollie's next call runs it again, so `work` must cope with having been done in part.
async fn once(
    marker: &str,
    work: impl std::future::Future<Output = Result<(), ApiError>>,
) -> Result<(), ApiError> {
    match store::start_job(marker, HANDLING_SECS)
        .await
        .map_err(|_| store_unavailable())?
    {
        store::Job::Done => return Ok(()),
        // Not 200: Mollie must call again in case the running call does not finish
        store::Job::Running => {
            return Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "in_progress",
                "the payment is being handled",
            ))
        }
        store::Job::Started => {}
    }
    if let Err(e) = work.await {
        let _ = store::delete_key(marker).await;
        return Err(e);
    }
    store::finish_job(marker, HANDLED_SECS)
        .await
        .map_err(|_| store_unavailable())
}

async fn purchase_paid(payment: &Value, payment_id: &str) -> Result<(), ApiError> {
    let days = days_at(payment, &["metadata", "days"])
        .ok_or_else(|| bad("metadata.days must be 1..=366"))?;
    let plan = str_at(payment, &["metadata", "plan"])
        .ok_or_else(|| bad("metadata.plan missing"))?
        .to_string();

    once(
        &format!("{PAYMENT_PREFIX}{payment_id}"),
        apply_purchase(payment, payment_id, &plan, days),
    )
    .await?;

    if payment
        .pointer("/metadata/subscription")
        .and_then(Value::as_bool)
        == Some(true)
    {
        once(
            &format!("{SUBSCRIBED_PREFIX}{payment_id}"),
            start_subscription(payment, payment_id, &plan, days),
        )
        .await?;
    }
    Ok(())
}

async fn apply_purchase(
    payment: &Value,
    payment_id: &str,
    plan: &str,
    days: u64,
) -> Result<(), ApiError> {
    // Applied by a call that was interrupted before it could finish
    let token_of_payment = format!("{TOKEN_PREFIX}{payment_id}");
    if store::get_value(&token_of_payment)
        .await
        .map_err(|_| store_unavailable())?
        .is_some()
    {
        return Ok(());
    }
    let paid = paid_payment(payment, payment_id);
    let token_id = if let Some(token_id) = str_at(payment, &["metadata", "token_id"]) {
        // Renewal of an existing token by its id; the payment is confirmed by Mollie
        match store::extend_paid_token(token_id, days * DAY, Some(paid)).await {
            Ok(Some(until)) => {
                tracing::info!(
                    event = "token_extended",
                    token_id,
                    token_kind = "paid",
                    reason = "checkout",
                    until
                );
                token_id.to_string()
            }
            Ok(None) => return Err(bad("token_id is unknown or past its retention period")),
            Err(_) => return Err(store_unavailable()),
        }
    } else {
        let order =
            str_at(payment, &["metadata", "order"]).ok_or_else(|| bad("metadata.order missing"))?;
        let limit = config::get()
            .plan_limit(plan)
            .ok_or_else(|| bad("unknown plan"))?;
        let created = store::create_token(Kind::Paid, plan, limit, days * DAY)
            .await
            .map_err(|_| store_unavailable())?;
        tracing::info!(event = "token_created", token_id = %created.id, token_kind = "paid", token_plan = plan);
        // Before the token is handed over, so that the receipt is there as soon as the buyer has it
        store::add_payment(&created.id, paid, days * DAY)
            .await
            .map_err(|_| store_unavailable())?;
        let claim = json!({ "token": created.token, "expiresAt": created.valid_until, "plan": plan, "limitPerMinute": limit });
        store::put(
            &format!("{CLAIM_PREFIX}{order}"),
            &claim.to_string(),
            CLAIM_WAIT_SECS,
        )
        .await
        .map_err(|_| store_unavailable())?;
        created.id
    };
    // The subscription step may need the id on a later webhook call
    store::put(&token_of_payment, &token_id, HANDLED_SECS)
        .await
        .map_err(|_| store_unavailable())
}

/// Id and date of a paid payment, stored with the token (receipts, withdrawal).
fn paid_payment<'a>(payment: &'a Value, payment_id: &'a str) -> store::Payment<'a> {
    store::Payment {
        id: payment_id,
        paid_at: str_at(payment, &["paidAt"]).unwrap_or(""),
    }
}

/// How long the ids of a token's subscription are kept after its last payment.
fn subscription_link_ttl() -> u64 {
    config::get().paid_retention_days.max(1) * 2 * DAY
}

/// After the first payment: charge again every `days` days, from the day the paid time ends.
async fn start_subscription(
    payment: &Value,
    payment_id: &str,
    plan: &str,
    days: u64,
) -> Result<(), ApiError> {
    let cfg = config::get();
    let customer_id = str_at(payment, &["customerId"])
        .ok_or_else(|| bad("customerId missing for a subscription"))?;
    let price = cfg
        .price(plan, days)
        .ok_or_else(|| bad("the offer no longer exists"))?;
    let public = cfg
        .public_url
        .as_deref()
        .ok_or_else(|| not_configured("PUBLIC_URL"))?;
    let token_id = store::get_value(&format!("{TOKEN_PREFIX}{payment_id}"))
        .await
        .map_err(|_| store_unavailable())?
        .ok_or_else(|| bad("token of the payment is unknown"))?;

    // The payment has already extended the token, which may have had time left before
    let paid_until = store::token_until(&token_id)
        .await
        .map_err(|_| store_unavailable())?
        .ok_or_else(|| bad("token of the payment is unknown"))?;

    let mut body = json!({
        "amount": { "currency": cfg.paid_currency, "value": price.amount },
        "interval": format!("{days} days"),
        "startDate": ymd(paid_until.max(store::now())),
        "description": format!("digitalrechnung.jetzt {plan}, {days} days"),
        "webhookUrl": format!("{public}/v1/mollie/webhook"),
        "metadata": { "product": PRODUCT, "token_id": token_id, "days": days, "plan": plan },
    });
    // The receipts of the later charges show the rate agreed at checkout
    let vat_rate = payment
        .pointer("/metadata/vat_rate")
        .cloned()
        .or_else(|| cfg.receipt.as_ref().map(|s| json!(s.vat_rate)));
    if let Some(vat_rate) = vat_rate {
        body["metadata"]["vat_rate"] = vat_rate;
    }
    let path = format!("/customers/{customer_id}/subscriptions");
    let created = call_ok(
        Method::POST,
        &path,
        Some(body),
        Some(&format!("pdfcraft-subscription-{payment_id}")),
    )
    .await?;
    tracing::info!(event = "subscription_created", token_id = %token_id, token_plan = plan);
    // Lets the token holder cancel it later; only Mollie ids, no customer data
    if let Some(subscription_id) = str_at(&created, &["id"]).filter(|id| valid_ref(id)) {
        store::put(
            &format!("{SUBSCRIPTION_OF_PREFIX}{token_id}"),
            &format!("{customer_id}/{subscription_id}"),
            subscription_link_ttl(),
        )
        .await
        .map_err(|_| store_unavailable())?;
    }
    // Withdrawn while the subscription was being created
    if store::is_withdrawn(payment_id)
        .await
        .map_err(|_| store_unavailable())?
    {
        end_subscription_of(&token_id, payment).await?;
    }
    Ok(())
}

/// A paid charge of a subscription: extends the token by the interval, at least to now + interval + grace.
async fn renewal_paid(payment: &Value, payment_id: &str) -> Result<(), ApiError> {
    let customer_id = str_at(payment, &["customerId"]).ok_or_else(|| bad("customerId missing"))?;
    let subscription_id =
        str_at(payment, &["subscriptionId"]).ok_or_else(|| bad("subscriptionId missing"))?;
    if !valid_ref(subscription_id) || !valid_ref(customer_id) {
        return Err(bad("invalid customer or subscription id"));
    }

    once(
        &format!("{PAYMENT_PREFIX}{payment_id}"),
        extend_for_subscription(payment, payment_id, customer_id, subscription_id),
    )
    .await
}

async fn extend_for_subscription(
    payment: &Value,
    payment_id: &str,
    customer_id: &str,
    subscription_id: &str,
) -> Result<(), ApiError> {
    let subscription = call_ok(
        Method::GET,
        &format!("/customers/{customer_id}/subscriptions/{subscription_id}"),
        None,
        None,
    )
    .await?;
    if str_at(&subscription, &["metadata", "product"]) != Some(PRODUCT) {
        return Err(bad("not a PDFCraft subscription"));
    }
    let token_id = str_at(&subscription, &["metadata", "token_id"])
        .ok_or_else(|| bad("subscription metadata.token_id missing"))?;
    let days = days_at(&subscription, &["metadata", "days"])
        .ok_or_else(|| bad("subscription metadata.days missing"))?;
    // Without this a long-running subscription could no longer be cancelled with the token
    store::keep(
        &format!("{SUBSCRIPTION_OF_PREFIX}{token_id}"),
        subscription_link_ttl(),
    )
    .await
    .map_err(|_| store_unavailable())?;
    let at_least = store::now() + (days + config::get().paid_grace_days) * DAY;
    let paid = paid_payment(payment, payment_id);
    match store::extend_paid_token_by_charge(token_id, days * DAY, at_least, paid).await {
        Ok(Some(until)) => {
            tracing::info!(
                event = "token_extended",
                token_id,
                token_kind = "paid",
                reason = "subscription_renewal",
                until
            );
            Ok(())
        }
        Ok(None) => Err(bad("token of the subscription no longer exists")),
        Err(_) => Err(store_unavailable()),
    }
}

fn is_fresh(payment: &Value, now: u64) -> bool {
    str_at(payment, &["paidAt"])
        .and_then(crate::receipt::unix_time)
        .is_some_and(|paid_at| (now as i64).saturating_sub(paid_at) < APPLY_WINDOW_SECS)
}

/// `POST /v1/mollie/webhook` (form body `id=tr_…`, no signature: the payment is fetched from Mollie)
pub async fn webhook(body: Bytes) -> Result<Response, ApiError> {
    ensure_enabled()?;
    let id = payment_id(&body).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_request",
            "form field `id` (tr_…) missing",
        )
    })?;
    let (status, payment) = call(Method::GET, &format!("/payments/{id}"), None, None).await?;
    if status == StatusCode::NOT_FOUND {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "unknown_payment",
            "Mollie does not know this payment",
        ));
    }
    if !status.is_success() {
        tracing::warn!(event = "mollie_error", status = status.as_u16());
        return Err(upstream("Mollie rejected the request"));
    }

    let (kind, result) = if str_at(&payment, &["status"]) != Some("paid") {
        ("other", Ok(()))
    } else if !is_fresh(&payment, store::now()) {
        // Answered with 200, so Mollie does not retry
        tracing::warn!(event = "mollie_old_payment_ignored", payment_id = %id);
        ("other", Ok(()))
    } else if store::is_withdrawn(&id)
        .await
        .map_err(|_| store_unavailable())?
    {
        // Also called for the refund of a withdrawal: never extends or subscribes again
        ("other", Ok(()))
    } else if str_at(&payment, &["sequenceType"]) == Some("recurring")
        && payment.get("subscriptionId").is_some()
    {
        // In its own task: Mollie closing the connection must not stop the steps halfway
        let task = tokio::spawn(async move { renewal_paid(&payment, &id).await });
        ("renewal", task.await.unwrap_or_else(|_| Err(interrupted())))
    } else if str_at(&payment, &["metadata", "product"]) == Some(PRODUCT) {
        let task = tokio::spawn(async move { purchase_paid(&payment, &id).await });
        (
            "purchase",
            task.await.unwrap_or_else(|_| Err(interrupted())),
        )
    } else {
        ("other", Ok(()))
    };
    crate::metrics::mollie_event(kind, if result.is_ok() { "ok" } else { "error" });
    result?;
    Ok(StatusCode::OK.into_response())
}

// ----------------------------------------------------- the holder's token

/// Properties of the token that made the request.
#[derive(Serialize, utoipa::ToSchema)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TokenInfo {
    /// `free`, `paid` or `service`.
    kind: &'static str,
    /// Public token id (not the secret).
    id: String,
    /// `free` for free tokens, otherwise the purchased plan.
    plan: String,
    /// PDFs per minute.
    limit_per_minute: u32,
    /// Maximum entries per bulk request.
    bulk_max: usize,
    /// End of the token (unix seconds); `null` if unknown or for a service token, which does not expire.
    #[schema(required = true)]
    expires_at: Option<u64>,
    /// Whether a subscription renews the token.
    subscription: bool,
}

/// Information about the calling token
///
/// Kind, plan, rate limit, bulk size and end date of the token used for the request. Does not cost a
/// rate-limit unit.
#[utoipa::path(
    get,
    path = "/v1/token",
    tag = "Token",
    operation_id = "getToken",
    responses((status = 200, description = "The token's properties.", body = TokenInfo, headers(("Cache-Control" = String, description = "Always `no-store`."))))
)]
pub async fn token_info(Extension(client): Extension<Client>) -> Result<Response, ApiError> {
    let until = if client.kind == Kind::Service {
        None
    } else {
        store::token_until(&client.id)
            .await
            .map_err(|_| store_unavailable())?
    };
    let subscription = client.kind == Kind::Paid
        && store::get_value(&format!("{SUBSCRIPTION_OF_PREFIX}{}", client.id))
            .await
            .map_err(|_| store_unavailable())?
            .is_some();
    Ok((
        [("cache-control", "no-store")],
        Json(TokenInfo {
            kind: client.kind.label(),
            id: client.id.clone(),
            plan: client.plan.clone(),
            limit_per_minute: client.limit,
            bulk_max: config::get().bulk_max(&client.plan),
            expires_at: until,
            subscription,
        }),
    )
        .into_response())
}

/// `POST /v1/subscription/cancel` (with the token): stops the Mollie subscription of this token.
/// The token stays valid until its current end; there will be no further charge.
pub async fn cancel_subscription(
    Extension(client): Extension<Client>,
) -> Result<Response, ApiError> {
    ensure_enabled()?;
    let no_subscription = || {
        ApiError::new(
            StatusCode::NOT_FOUND,
            "no_subscription",
            "this token has no running subscription",
        )
    };
    if client.kind != Kind::Paid {
        return Err(no_subscription());
    }
    let key = format!("{SUBSCRIPTION_OF_PREFIX}{}", client.id);
    let stored = store::get_value(&key)
        .await
        .map_err(|_| store_unavailable())?
        .ok_or_else(no_subscription)?;
    let (customer_id, subscription_id) = stored
        .split_once('/')
        .filter(|(c, s)| valid_ref(c) && valid_ref(s))
        .ok_or_else(no_subscription)?;
    delete_subscription(customer_id, subscription_id).await?;
    store::delete_key(&key)
        .await
        .map_err(|_| store_unavailable())?;
    crate::metrics::mollie_event("cancel", "ok");
    tracing::info!(event = "subscription_cancelled", token_id = %client.id, token_plan = %client.plan);
    Ok(Json(json!({ "cancelled": true })).into_response())
}

async fn delete_subscription(customer_id: &str, subscription_id: &str) -> Result<(), ApiError> {
    let (status, json) = call(
        Method::DELETE,
        &format!("/customers/{customer_id}/subscriptions/{subscription_id}"),
        None,
        None,
    )
    .await?;
    // 404: Mollie no longer knows it (already cancelled); either way nothing is charged any more
    if !status.is_success() && status != StatusCode::NOT_FOUND {
        crate::metrics::mollie_event("cancel", "error");
        tracing::warn!(
            event = "mollie_error",
            status = status.as_u16(),
            detail = str_at(&json, &["detail"]).unwrap_or("")
        );
        return Err(upstream("Mollie could not cancel the subscription"));
    }
    Ok(())
}

/// Ends the subscription a payment belongs to (for withdrawals): the one that charged it, or for a
/// first payment the stored one of the token with the same Mollie customer. A one-off payment has no
/// customer and therefore no subscription.
pub(crate) async fn end_subscription_of(token_id: &str, payment: &Value) -> Result<(), ApiError> {
    let Some(customer_id) = str_at(payment, &["customerId"]).filter(|id| valid_ref(id)) else {
        return Ok(());
    };
    let key = format!("{SUBSCRIPTION_OF_PREFIX}{token_id}");
    let stored = store::get_value(&key)
        .await
        .map_err(|_| store_unavailable())?;
    let stored = stored
        .as_deref()
        .and_then(|v| v.split_once('/'))
        .filter(|(c, s)| *c == customer_id && valid_ref(s))
        .map(|(_, s)| s);
    let Some(subscription_id) = str_at(payment, &["subscriptionId"])
        .filter(|id| valid_ref(id))
        .or(stored)
    else {
        return Ok(());
    };
    delete_subscription(customer_id, subscription_id).await?;
    if stored == Some(subscription_id) {
        store::delete_key(&key)
            .await
            .map_err(|_| store_unavailable())?;
    }
    tracing::info!(
        event = "subscription_cancelled",
        token_id,
        reason = "withdrawal"
    );
    Ok(())
}

/// After a withdrawal: a subscription of the token that has not started yet starts when the remaining
/// paid time ends, so that there is no gap. An error means that the operator has to look at it; always
/// the case if the token could not be shortened (`shortened`) and has such a subscription.
pub(crate) async fn move_subscription_start(
    token_id: &str,
    shortened: bool,
) -> Result<(), ApiError> {
    let stored = store::get_value(&format!("{SUBSCRIPTION_OF_PREFIX}{token_id}"))
        .await
        .map_err(|_| store_unavailable())?;
    let Some((customer_id, subscription_id)) = stored
        .as_deref()
        .and_then(|v| v.split_once('/'))
        .filter(|(c, s)| valid_ref(c) && valid_ref(s))
    else {
        return Ok(());
    };
    let path = format!("/customers/{customer_id}/subscriptions/{subscription_id}");
    let (status, subscription) = call(Method::GET, &path, None, None).await?;
    if status == StatusCode::NOT_FOUND {
        return Ok(());
    }
    if !status.is_success() {
        return Err(upstream("Mollie rejected the request"));
    }
    let start = str_at(&subscription, &["startDate"]).unwrap_or("");
    let now = store::now();
    // ISO dates compare like text; a subscription that has started keeps its rhythm
    if str_at(&subscription, &["status"]) != Some("active") || start <= ymd(now).as_str() {
        return Ok(());
    }
    if !shortened {
        return Err(upstream("the end of the token is not known yet"));
    }
    let token_end = store::token_until(token_id)
        .await
        .map_err(|_| store_unavailable())?
        .unwrap_or(0);
    let new_start = ymd(token_end.max(now));
    if start <= new_start.as_str() {
        return Ok(());
    }
    call_ok(
        Method::PATCH,
        &path,
        Some(json!({ "startDate": new_start })),
        None,
    )
    .await?;
    tracing::info!(
        event = "subscription_start_moved",
        token_id,
        reason = "withdrawal"
    );
    Ok(())
}

// -------------------------------------------------------------------- claim

#[derive(Deserialize)]
pub struct ClaimQuery {
    order: String,
}

/// `GET /v1/tokens/claim?order=…`: returns the token of a finished purchase; after the first read it can be read again for ten minutes, then never.
pub async fn claim(Query(q): Query<ClaimQuery>) -> Result<Response, ApiError> {
    ensure_enabled()?;
    let valid_id = q.order.len() <= 64 && q.order.bytes().all(|b| b.is_ascii_alphanumeric());
    let found = if valid_id {
        match store::take_value(&format!("{CLAIM_PREFIX}{}", q.order))
            .await
            .map_err(|_| store_unavailable())?
        {
            Some(json) => {
                // Best effort: keep a copy for a short grace period
                let _ = store::put(
                    &format!("{CLAIMED_PREFIX}{}", q.order),
                    &json,
                    CLAIM_GRACE_SECS,
                )
                .await;
                Some(json)
            }
            None => store::get_value(&format!("{CLAIMED_PREFIX}{}", q.order))
                .await
                .map_err(|_| store_unavailable())?,
        }
    } else {
        None
    };
    match found {
        Some(json) => Ok((
            StatusCode::OK,
            [
                ("content-type", "application/json"),
                ("cache-control", "no-store"),
            ],
            json,
        )
            .into_response()),
        None => Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "no token waiting for this order (payment pending, or already collected)",
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_are_civil_utc() {
        assert_eq!(ymd(0), "1970-01-01");
        assert_eq!(ymd(951_782_400), "2000-02-29");
        assert_eq!(ymd(1_700_000_000), "2023-11-14");
        assert_eq!(ymd(1_700_000_000 + 31 * DAY), "2023-12-15");
    }

    #[test]
    fn only_fresh_payments_change_a_token() {
        // 2027-01-01T00:00:00Z
        let now = 1_798_761_600;
        let paid = |at: &str| json!({ "status": "paid", "paidAt": at });
        assert!(is_fresh(&paid("2026-12-31T23:00:00+00:00"), now));
        assert!(is_fresh(&paid("2026-12-18T00:00:01+00:00"), now));
        assert!(!is_fresh(&paid("2026-12-18T00:00:00+00:00"), now));
        assert!(!is_fresh(&paid("2026-11-01T00:00:00+00:00"), now));
        assert!(!is_fresh(&paid("yesterday"), now));
        assert!(!is_fresh(&json!({ "status": "paid" }), now));
        const { assert!(APPLY_WINDOW_SECS < HANDLED_SECS as i64) };
    }

    #[test]
    fn webhook_body_needs_a_payment_id() {
        assert_eq!(
            payment_id(b"id=tr_WDqYK6vllg"),
            Some("tr_WDqYK6vllg".into())
        );
        assert_eq!(payment_id(b"foo=1&id=tr_abc"), Some("tr_abc".into()));
        assert_eq!(payment_id(b"id=sub_abc"), None);
        assert_eq!(payment_id(b"id=tr_../x"), None);
        assert_eq!(payment_id(b"id=tr_"), None);
        assert_eq!(payment_id(b""), None);
    }

    #[test]
    fn metadata_days_come_as_number_or_string() {
        let v = json!({ "metadata": { "a": 31, "b": "7", "c": 400, "d": "x" } });
        assert_eq!(days_at(&v, &["metadata", "a"]), Some(31));
        assert_eq!(days_at(&v, &["metadata", "b"]), Some(7));
        assert_eq!(days_at(&v, &["metadata", "c"]), None);
        assert_eq!(days_at(&v, &["metadata", "d"]), None);
    }

    #[test]
    fn redirect_keeps_existing_query() {
        assert_eq!(
            redirect_url("https://x.example/app/", "ab12")
                .ok()
                .as_deref(),
            Some("https://x.example/app/?order=ab12")
        );
        assert_eq!(
            redirect_url("https://x.example/app/?lang=de", "ab12")
                .ok()
                .as_deref(),
            Some("https://x.example/app/?lang=de&order=ab12")
        );
    }
}
