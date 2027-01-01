//! Receipts of token payments: a small-amount invoice (§ 33 UStDV) as PDF.
//!
//! * `GET /v1/receipts` lists the payments of the calling purchased token (ids and dates, stored by
//!   the webhook in `mollie.rs`).
//! * `GET /v1/receipts/{paymentId}?lang=de|en` renders the receipt from what Mollie says about that
//!   payment at this moment. Nothing is stored or cached; the same payment and PDFCraft version give
//!   the same bytes.
//!
//! Only the token of a payment opens its receipt, also after the token expired (as long as it is
//! retained). Mollie's `details` (payer name, account) are never read.

use crate::config::{self, ReceiptSeller};
use crate::invoice::{escape, valid_date, FONTS};
use crate::mollie::{self, days_at, str_at};
use crate::store::{self, Client};
use crate::ApiError;
use axum::{
    extract::{Extension, Path, Query, Request},
    http::{header, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

/// Layout shared with the other documents, then the receipt itself.
const TEMPLATE: &str = concat!(
    include_str!("../../frontend/src/template/layout.typ"),
    "\n",
    include_str!("../../frontend/src/template/receipt.typ"),
);

/// Upper limit of a small-amount invoice (§ 33 UStDV): 250 euros including VAT.
const MAX_GROSS_CENTS: i64 = 25_000;
const DAY: i64 = 86_400;

/// What the receipt shows about one payment.
#[derive(Debug, PartialEq)]
struct Receipt {
    payment_id: String,
    /// Date of the payment in Germany
    date: (i32, u32, u32),
    plan: String,
    days: u64,
    gross: i64,
    vat_rate: u32,
    test: bool,
}

fn unknown() -> ApiError {
    ApiError::new(
        StatusCode::NOT_FOUND,
        "unknown_receipt",
        "no receipt for this payment",
    )
}

fn unavailable() -> ApiError {
    ApiError::new(
        StatusCode::CONFLICT,
        "receipt_unavailable",
        "no receipt can be issued for this payment",
    )
}

/// Like the token check of the other `/v1` endpoints, but an expired purchased token that is still
/// retained is accepted: it can fetch its receipts and nothing else.
pub async fn auth(req: Request, next: Next) -> Response {
    if !config::get().receipts_enabled() {
        return ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "receipts are not enabled",
        )
        .into_response();
    }
    retained_token_auth(
        req,
        next,
        "receipts need the purchased token of the payment",
    )
    .await
}

/// Accepts a purchased token, also an expired one that is still retained (for receipts and
/// withdrawals, see `withdrawal.rs`).
pub(crate) async fn retained_token_auth(
    mut req: Request,
    next: Next,
    denied: &'static str,
) -> Response {
    if !store::is_configured() {
        return crate::v1::store_unavailable().into_response();
    }
    let presented = crate::v1::presented_key(&req).unwrap_or_default();
    match store::lookup_retained(&presented).await {
        Err(_) => {
            crate::metrics::auth_failure("store_unavailable");
            crate::v1::store_unavailable().into_response()
        }
        Ok(None) => {
            crate::metrics::auth_failure("invalid_token");
            tracing::warn!(event = "auth_failed", reason = "invalid_token");
            crate::v1::unauthorized(denied)
        }
        Ok(Some(client)) => {
            req.extensions_mut().insert(client.clone());
            let mut response = next.run(req).await;
            response.extensions_mut().insert(client);
            response
        }
    }
}

/// `GET /v1/receipts`: the payments of this token, newest first.
pub async fn list(Extension(client): Extension<Client>) -> Result<Response, ApiError> {
    let receipts: Vec<Value> = store::payments(&client.id)
        .await
        .map_err(|_| crate::v1::store_unavailable())?
        .into_iter()
        .map(|(payment_id, paid_at)| {
            let date = german_day(&paid_at).map(|(y, m, d)| format!("{y:04}-{m:02}-{d:02}"));
            json!({ "paymentId": payment_id, "paidAt": paid_at, "date": date })
        })
        .collect();
    Ok((
        [("cache-control", "no-store")],
        Json(json!({ "receipts": receipts })),
    )
        .into_response())
}

#[derive(Deserialize)]
pub struct ReceiptQuery {
    lang: Option<String>,
}

/// `GET /v1/receipts/{paymentId}?lang=de|en`: the PDF; costs one invoice of the rate limit.
pub async fn pdf(
    Extension(client): Extension<Client>,
    Path(payment_id): Path<String>,
    Query(query): Query<ReceiptQuery>,
) -> Result<Response, ApiError> {
    let en = match query.lang.as_deref() {
        None | Some("de") => false,
        Some("en") => true,
        Some(_) => {
            return Err(ApiError::new(
                StatusCode::BAD_REQUEST,
                "invalid_request",
                "lang must be `de` or `en`",
            ))
        }
    };
    let seller = config::get().receipt.as_ref().ok_or_else(unknown)?;
    // The same answer for foreign and unknown ids: the id alone gives no access
    if !mollie::valid_payment_id(&payment_id)
        || !store::has_payment(&client.id, &payment_id)
            .await
            .map_err(|_| crate::v1::store_unavailable())?
    {
        return Err(unknown());
    }
    crate::v1::take_tokens(&client, 1).await?;

    let (status, payment) =
        mollie::call(Method::GET, &format!("/payments/{payment_id}"), None, None).await?;
    if status == StatusCode::NOT_FOUND {
        return Err(unknown());
    }
    if !status.is_success() {
        return Err(mollie::upstream("Mollie rejected the request"));
    }
    let metadata = metadata_of(&payment).await?;
    let receipt = receipt_of(
        &payment,
        &metadata,
        &payment_id,
        &client.plan,
        seller.vat_rate,
    )?;
    let pdf = crate::render_pdf(TEMPLATE, data(&receipt, seller, en), Vec::new()).await?;
    let name = if en { "receipt" } else { "beleg" };
    Ok((
        [
            (header::CONTENT_TYPE, "application/pdf".to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{name}-{payment_id}.pdf\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        pdf,
    )
        .into_response())
}

/// The metadata that describes the sale: of the payment itself, or for a subscription charge of its
/// subscription (which Mollie keeps after it was cancelled).
pub(crate) async fn metadata_of(payment: &Value) -> Result<Value, ApiError> {
    if str_at(payment, &["metadata", "product"]).is_some() {
        return Ok(payment["metadata"].clone());
    }
    let (Some(customer_id), Some(subscription_id)) = (
        str_at(payment, &["customerId"]).filter(|id| mollie::valid_ref(id)),
        str_at(payment, &["subscriptionId"]).filter(|id| mollie::valid_ref(id)),
    ) else {
        return Err(unavailable());
    };
    let mut subscription = mollie::call_ok(
        Method::GET,
        &format!("/customers/{customer_id}/subscriptions/{subscription_id}"),
        None,
        None,
    )
    .await?;
    Ok(subscription["metadata"].take())
}

/// Checks that a receipt may be issued for `payment` and collects its content.
fn receipt_of(
    payment: &Value,
    metadata: &Value,
    payment_id: &str,
    token_plan: &str,
    configured_rate: u32,
) -> Result<Receipt, ApiError> {
    if str_at(payment, &["status"]) != Some("paid")
        || str_at(metadata, &["product"]) != Some(mollie::PRODUCT)
    {
        return Err(unavailable());
    }
    // Mollie keeps the status `paid` after a refund or chargeback and reports them as amounts
    let returned = ["amountRefunded", "amountChargedBack"].iter().any(|field| {
        payment
            .get(*field)
            .filter(|amount| !amount.is_null())
            .is_some_and(|amount| str_at(amount, &["value"]).and_then(cents_of) != Some(0))
    });
    if returned {
        return Err(ApiError::new(
            StatusCode::CONFLICT,
            "receipt_refunded",
            "the payment was refunded or charged back",
        ));
    }
    let gross = str_at(payment, &["amount", "value"])
        .and_then(cents_of)
        .filter(|cents| (1..=MAX_GROSS_CENTS).contains(cents))
        .filter(|_| str_at(payment, &["amount", "currency"]) == Some("EUR"))
        .ok_or_else(unavailable)?;
    // Old subscriptions carry neither plan nor rate
    let vat_rate = metadata
        .get("vat_rate")
        .and_then(|v| v.as_u64().or_else(|| v.as_str()?.parse().ok()))
        .and_then(|rate| u32::try_from(rate).ok())
        .filter(|rate| (1..=100).contains(rate))
        .unwrap_or(configured_rate);
    Ok(Receipt {
        payment_id: payment_id.to_string(),
        date: str_at(payment, &["paidAt"])
            .and_then(german_day)
            .ok_or_else(unavailable)?,
        plan: str_at(metadata, &["plan"])
            .unwrap_or(token_plan)
            .to_string(),
        days: days_at(metadata, &["days"]).ok_or_else(unavailable)?,
        gross,
        vat_rate,
        test: str_at(payment, &["mode"]) == Some("test"),
    })
}

/// Mollie amounts are strings with two decimals (`"2.90"`).
pub(crate) fn cents_of(value: &str) -> Option<i64> {
    let (euros, cents) = value.split_once('.')?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if !digits(euros) || euros.len() > 9 || !digits(cents) || cents.len() != 2 {
        return None;
    }
    Some(euros.parse::<i64>().ok()? * 100 + cents.parse::<i64>().ok()?)
}

/// The VAT contained in a gross amount, rounded half up to whole cents.
fn included_vat(gross: i64, rate: u32) -> i64 {
    let (rate, whole) = (i64::from(rate), 100 + i64::from(rate));
    (2 * gross * rate + whole) / (2 * whole)
}

/// Unix seconds of an ISO 8601 time such as `2026-12-31T23:30:00+00:00`.
pub(crate) fn unix_time(iso: &str) -> Option<i64> {
    let (date, time) = iso.split_once('T')?;
    let two = |s: &str| {
        s.parse::<i64>()
            .ok()
            .filter(|_| s.len() == 2 && s.bytes().all(|b| b.is_ascii_digit()))
    };
    let clock = |from: usize| time.get(from..from + 2).and_then(two);
    let seconds = clock(0)? * 3600 + clock(3)? * 60 + clock(6)?;
    let zone = time.get(8..)?;
    let zone = zone.strip_prefix('.').map_or(zone, |fraction| {
        fraction.trim_start_matches(|c: char| c.is_ascii_digit())
    });
    let offset = if zone == "Z" {
        0
    } else {
        let sign = match zone.get(..1)? {
            "+" => 1,
            "-" => -1,
            _ => return None,
        };
        let (hours, minutes) = zone.get(1..)?.split_once(':')?;
        sign * (two(hours)? * 3600 + two(minutes)? * 60)
    };
    Some(crate::interest::days(valid_date(date)?) * DAY + seconds - offset)
}

/// Calendar date in Germany (CET / CEST) of such a time.
pub(crate) fn german_day(iso: &str) -> Option<(i32, u32, u32)> {
    let utc = unix_time(iso)?;
    valid_date(&crate::interest::iso(
        (utc + german_offset(utc)?).div_euclid(DAY),
    ))
}

/// Offset of German time to UTC (seconds) at this moment: 2 h in summer time, otherwise 1 h.
pub(crate) fn german_offset(utc: i64) -> Option<i64> {
    let year = valid_date(&crate::interest::iso(utc.div_euclid(DAY)))?.0;
    // Summer time: from the last Sunday of March to the last Sunday of October, 01:00 UTC
    let change = |month| {
        let last = crate::interest::days((year, month, 31));
        // 1970-01-01 was a Thursday; 0 = Sunday
        (last - (last + 4).rem_euclid(7)) * DAY + 3600
    };
    let summer = (change(3)..change(10)).contains(&utc);
    Some(if summer { 7200 } else { 3600 })
}

fn data(receipt: &Receipt, seller: &ReceiptSeller, en: bool) -> Value {
    let euro = |cents: i64| format!("{}\u{a0}€", crate::einvoice::money(i128::from(cents)));
    let mut plan = receipt.plan.chars();
    let plan: String = plan
        .next()
        .map(|c| c.to_uppercase().chain(plan).collect())
        .unwrap_or_default();
    let days = receipt.days;
    let service = if en {
        let unit = if days == 1 { "day" } else { "days" };
        format!("1 × access to digitalrechnung.jetzt, {plan} plan, {days} {unit} (PDF generation without watermark)")
    } else {
        let unit = if days == 1 { "Tag" } else { "Tage" };
        format!("1 × Zugang zu digitalrechnung.jetzt, Tarif {plan}, Laufzeit {days} {unit} (PDF-Erzeugung ohne Wasserzeichen)")
    };
    let tax = included_vat(receipt.gross, receipt.vat_rate);
    let (year, month, day) = receipt.date;
    let optional = |value: &Option<String>| value.as_deref().map(escape).unwrap_or_default();
    json!({
        "doc": {
            "kind": "receipt",
            "number": "",
            "dateText": crate::einvoice::german_date(receipt.date),
            "year": year,
            "month": month,
            "day": day,
            "intro": "",
            "closing": "",
            // The shared layout defines an address field; a receipt never prints it
            "recipient": { "name": "", "address": "", "city": "" },
            "receipt": {
                "reference": escape(&receipt.payment_id),
                "service": escape(&service),
                "gross": euro(receipt.gross),
                "net": euro(receipt.gross - tax),
                "tax": euro(tax),
                "vatRate": receipt.vat_rate,
                "vatId": optional(&seller.vat_id),
                "taxNr": optional(&seller.tax_nr),
            },
        },
        "settings": {
            "sender": {
                "name": escape(&seller.name),
                "address": escape(&seller.street),
                "city": escape(&seller.city),
                "email": "",
                "phone": "",
            },
            "bank": {},
            "accentColor": "#241259",
            "design": "classic",
            "locale": if en { "en-de" } else { "de-de" },
            "font": FONTS[0],
            "footer": "",
            "footerMode": "free",
            "watermark": if receipt.test { "TEST" } else { "" },
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn payment(amount: &str) -> Value {
        json!({
            "id": "tr_WDqYK6vllg",
            "mode": "live",
            "status": "paid",
            "paidAt": "2026-12-27T10:00:00+00:00",
            "amount": { "currency": "EUR", "value": amount },
            "details": { "consumerName": "Erika Mustermann", "consumerAccount": "DE89370400440532013000" },
            "metadata": { "product": "pdfcraft-token", "plan": "starter", "days": 31, "order": "secretorder", "vat_rate": 19 },
        })
    }

    fn seller() -> ReceiptSeller {
        ReceiptSeller {
            name: "maltina.pro UG (haftungsbeschränkt)".into(),
            street: "Erkrather Str. 401".into(),
            city: "40231 Düsseldorf".into(),
            vat_rate: 19,
            vat_id: Some("DE123456789".into()),
            tax_nr: None,
        }
    }

    fn check(payment: &Value) -> Result<Receipt, &'static str> {
        receipt_of(payment, &payment["metadata"], "tr_WDqYK6vllg", "pro", 7).map_err(|e| e.code)
    }

    #[test]
    fn vat_is_taken_out_of_the_gross_amount() {
        for (gross, tax) in [(290, 46), (2400, 383), (291, 46), (990, 158), (25000, 3992)] {
            assert_eq!(included_vat(gross, 19), tax, "{gross}");
        }
        // half a cent is rounded up
        assert_eq!(included_vat(3, 100), 2);
        assert_eq!(cents_of("2.90"), Some(290));
        for bad in ["2.9", "2", "-2.90", "2,90", "", "1e3.00", "+1.00"] {
            assert_eq!(cents_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn date_is_the_day_of_payment_in_germany() {
        let day = |iso| german_day(iso).unwrap();
        // winter: UTC+1, so 23:00 UTC is already the next day
        assert_eq!(day("2026-12-31T22:59:59+00:00"), (2026, 12, 31));
        assert_eq!(day("2026-12-31T23:00:00+00:00"), (2027, 1, 1));
        assert_eq!(day("2026-03-14T23:00:00.000Z"), (2026, 3, 15));
        // summer: UTC+2
        assert_eq!(day("2026-06-30T21:59:59+00:00"), (2026, 6, 30));
        assert_eq!(day("2026-06-30T22:00:00+00:00"), (2026, 7, 1));
        // 2026: summer time from 29 March to 25 October
        assert_eq!(day("2026-03-28T22:30:00+00:00"), (2026, 3, 28));
        assert_eq!(day("2026-03-29T22:30:00+00:00"), (2026, 3, 30));
        assert_eq!(day("2026-10-24T22:30:00+00:00"), (2026, 10, 25));
        assert_eq!(day("2026-10-25T22:30:00+00:00"), (2026, 10, 25));
        // other offsets are converted
        assert_eq!(day("2027-01-01T01:00:00+05:00"), (2026, 12, 31));
        for bad in ["", "2026-12-31", "2026-12-31T23:00", "2026-13-01T00:00:00Z"] {
            assert_eq!(german_day(bad), None, "{bad}");
        }
    }

    #[test]
    fn receipt_needs_a_paid_unrefunded_pdfcraft_payment_in_euro() {
        let ok = check(&payment("2.90")).unwrap();
        assert_eq!(
            (ok.date, ok.gross, ok.days, ok.vat_rate, ok.test),
            ((2026, 12, 27), 290, 31, 19, false)
        );
        assert_eq!(ok.plan, "starter");
        assert_eq!(check(&payment("250.00")).unwrap().gross, 25000);
        assert_eq!(check(&payment("250.01")), Err("receipt_unavailable"));

        let changed = |pointer: &str, value: Value| {
            let mut p = payment("2.90");
            *p.pointer_mut(pointer).unwrap() = value;
            check(&p)
        };
        for (pointer, value) in [
            ("/status", json!("open")),
            ("/status", json!("expired")),
            ("/amount/currency", json!("USD")),
            ("/metadata/product", json!("another-shop")),
            ("/paidAt", Value::Null),
        ] {
            assert_eq!(
                changed(pointer, value),
                Err("receipt_unavailable"),
                "{pointer}"
            );
        }
        for field in ["amountRefunded", "amountChargedBack"] {
            let mut p = payment("2.90");
            p[field] = json!({ "currency": "EUR", "value": "0.00" });
            assert!(check(&p).is_ok(), "{field}");
            p[field]["value"] = json!("0.01");
            assert_eq!(check(&p), Err("receipt_refunded"), "{field}");
        }
        assert!(changed("/mode", json!("test")).unwrap().test);
    }

    #[test]
    fn missing_plan_and_rate_fall_back_to_token_and_configuration() {
        let mut p = payment("2.90");
        p["metadata"] = json!({ "product": "pdfcraft-token", "days": "31" });
        let receipt = check(&p).unwrap();
        assert_eq!((receipt.plan.as_str(), receipt.vat_rate), ("pro", 7));
    }

    #[test]
    fn shows_the_sale_and_no_secrets_or_payer_data() {
        let receipt = check(&payment("2.90")).unwrap();
        let de = data(&receipt, &seller(), false);
        assert_eq!(
            de["doc"]["receipt"]["service"],
            "1 × Zugang zu digitalrechnung.jetzt, Tarif Starter, Laufzeit 31 Tage (PDF-Erzeugung ohne Wasserzeichen)"
        );
        assert_eq!(de["doc"]["receipt"]["gross"], "2,90\u{a0}€");
        assert_eq!(de["doc"]["receipt"]["tax"], "0,46\u{a0}€");
        assert_eq!(de["doc"]["receipt"]["net"], "2,44\u{a0}€");
        assert_eq!(de["doc"]["receipt"]["vatRate"], 19);
        assert_eq!(de["doc"]["dateText"], "27.12.2026");
        assert_eq!(de["settings"]["watermark"], "");
        let en = data(&receipt, &seller(), true);
        assert_eq!(
            en["doc"]["receipt"]["service"],
            "1 × access to digitalrechnung.jetzt, Starter plan, 31 days (PDF generation without watermark)"
        );
        let all = format!("{de}{en}");
        for secret in ["secretorder", "Mustermann", "DE8937"] {
            assert!(!all.contains(secret), "{secret}");
        }
    }

    #[tokio::test]
    async fn renders_the_same_bytes_every_time() {
        for (name, amount, mode, en) in [
            ("receipt-de", "2.90", "live", false),
            ("receipt-en", "24.00", "live", true),
            ("receipt-test", "2.90", "test", false),
        ] {
            let mut p = payment(amount);
            p["mode"] = json!(mode);
            let data = data(&check(&p).unwrap(), &seller(), en);
            let first = crate::render_pdf(TEMPLATE, data.clone(), Vec::new())
                .await
                .unwrap_or_else(|e| panic!("{name}: {}", e.details));
            let second = crate::render_pdf(TEMPLATE, data, Vec::new())
                .await
                .unwrap_or_else(|e| panic!("{name}: {}", e.details));
            assert!(first.starts_with(b"%PDF"), "{name}");
            assert!(first == second, "{name} differs between two renderings");
            if let Ok(dir) = std::env::var("PDF_OUT") {
                std::fs::write(format!("{dir}/{name}.pdf"), first).unwrap();
            }
        }
    }
}
