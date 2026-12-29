//! Withdrawal from the contract (Widerruf, § 356a BGB) with a confirmation of receipt as PDF.
//!
//! * `GET /v1/withdrawals` (with the purchased token) lists its payments of the withdrawal period.
//! * `POST /v1/withdrawals` (with the token) withdraws one of them: the backend refunds the full
//!   amount at Mollie, ends its subscription and removes its time from the token. Steps that fail are
//!   left to the operator.
//! * `POST /v1/withdrawals/manual` (public) only records a withdrawal named by a payment id or a
//!   token id. The id alone never refunds or blocks anything; the operator handles it.
//!
//! Stored are only the payment or token id, the time of receipt and the state (`store.rs`). The name
//! is written into the confirmation and nowhere else: it is neither stored nor logged, and the PDF is
//! not kept. Operator CLI: `pdfcraft-backend withdrawals list | done <id>`.

use crate::config;
use crate::invoice::{escape, valid_date, FONTS};
use crate::mollie::{self, str_at};
use crate::receipt::{cents_of, german_day, german_offset};
use crate::store::{self, Client, Kind};
use crate::ApiError;
use axum::{
    extract::{rejection::JsonRejection, Extension, Json, Request},
    http::{header, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

/// Layout shared with the other documents, then the confirmation itself.
const TEMPLATE: &str = concat!(
    include_str!("../../frontend/src/template/layout.typ"),
    "\n",
    include_str!("../../frontend/src/template/withdrawal.typ"),
);

/// Withdrawal period (§ 355 (2) BGB).
const PERIOD_DAYS: i64 = 14;
/// Requests per minute of one token, and of all withdrawals without a token together.
const PER_TOKEN_PER_MINUTE: u32 = 20;
const MANUAL_PER_MINUTE: u32 = 10;
/// Withdrawals without a token are refused while this many are open.
const MAX_OPEN: usize = 500;
const NAME_MAX: usize = 200;
const DAY: i64 = 86_400;
const CONTACT: &str = "hello@maltina.pro";

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    De,
    En,
}

impl Lang {
    fn pick<'a>(self, de: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::De => de,
            Lang::En => en,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TokenRequest {
    payment_id: String,
    name: String,
    lang: Lang,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualRequest {
    /// Payment id (`tr_…`) or token id (`pk_<id>`)
    reference: String,
    name: String,
    lang: Lang,
}

/// What happened, for the text of the confirmation.
enum Outcome {
    /// Refunded; `complete` = nothing is left for the operator
    Refunded {
        cents: Option<i64>,
        complete: bool,
    },
    Open,
    Manual,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Confirmation {
    reference: String,
    received_at: String,
    received_text: String,
    status: &'static str,
    status_text: String,
    declaration: String,
    file_name: String,
    /// Base64; `null` if the PDF could not be created (the page then shows the texts)
    pdf: Option<String>,
}

/// Buyers can withdraw whenever Mollie is reachable, also after sales were switched off.
fn ensure_enabled() -> Result<(), ApiError> {
    config::get()
        .mollie_api_key
        .is_some()
        .then_some(())
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                "withdrawals are not enabled",
            )
        })
}

/// Like the receipts: the purchased token, also an expired one that is still retained.
pub async fn auth(req: Request, next: Next) -> Response {
    if let Err(e) = ensure_enabled() {
        return e.into_response();
    }
    crate::receipt::retained_token_auth(
        req,
        next,
        "withdrawals need the purchased token of the payment",
    )
    .await
}

/// A rate limit of its own, so that PDF generation can never block a withdrawal.
async fn limit(bucket: String, per_minute: u32) -> Result<(), ApiError> {
    let client = Client {
        id: bucket,
        kind: Kind::Paid,
        plan: "withdrawal".into(),
        limit: per_minute,
        created: None,
    };
    match store::take(&client, 1).await.map_err(unavailable)? {
        Ok(()) => Ok(()),
        Err(wait) => {
            let mut error = ApiError::new(
                StatusCode::TOO_MANY_REQUESTS,
                "rate_limited",
                format!("too many requests; try again or write to {CONTACT}"),
            );
            error.retry_after = Some(wait);
            Err(error)
        }
    }
}

fn unavailable(_: store::Unavailable) -> ApiError {
    crate::v1::store_unavailable()
}

/// A fixed message: parser errors could quote the name.
fn invalid_body(_: JsonRejection) -> ApiError {
    ApiError::new(
        StatusCode::BAD_REQUEST,
        "invalid_request",
        "invalid JSON body",
    )
}

/// One line of text; tokens pasted into the name field would end up in the PDF.
fn check_name(name: &str) -> Result<&str, ApiError> {
    let name = name.trim();
    let token = ["pk_", "pf_", "ps_"].iter().any(|p| name.contains(p));
    if name.is_empty()
        || name.chars().count() > NAME_MAX
        || name.chars().any(char::is_control)
        || token
    {
        return Err(ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_name",
            format!("name must be 1 to {NAME_MAX} characters in one line, without tokens"),
        ));
    }
    Ok(name)
}

/// A payment id, or the token id `pk_<id>`. Of a whole pasted token only the id is kept.
fn manual_reference(input: &str) -> Option<String> {
    let input = input.trim();
    if mollie::valid_payment_id(input) {
        return Some(input.to_string());
    }
    let id = input.strip_prefix("pk_")?.split('_').next()?;
    ((1..=64).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("pk_{id}"))
}

/// Easter Sunday as days since 1970-01-01 (Meeus / Jones / Butcher).
fn easter(year: i32) -> i64 {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let n = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    crate::interest::days((year, (n / 31) as u32, (n % 31 + 1) as u32))
}

/// Not a Saturday, Sunday or public holiday. Holidays of single states count too, in favor of the
/// consumer, as their home state is unknown.
fn is_working_day(day: i64) -> bool {
    // 1970-01-01 was a Thursday; 0 = Sunday
    let weekday = (day + 4).rem_euclid(7);
    let Some((year, month, date)) = valid_date(&crate::interest::iso(day)) else {
        return true;
    };
    let fixed = [
        (1, 1),
        (1, 6),
        (3, 8),
        (5, 1),
        (8, 15),
        (9, 20),
        (10, 3),
        (10, 31),
        (11, 1),
        (12, 25),
        (12, 26),
    ];
    let from_easter = day - easter(year);
    // Buß- und Bettag: the Wednesday between 16 and 22 November
    let repentance = month == 11 && weekday == 3 && (16..=22).contains(&date);
    !(weekday == 0
        || weekday == 6
        || fixed.contains(&(month, date))
        || [-2, 1, 39, 50, 60].contains(&from_easter)
        || repentance)
}

/// Last day of the withdrawal period (days since 1970-01-01): 14 days after the day of payment in
/// Germany, or the next working day after that (§ 193 BGB).
fn last_day(paid: (i32, u32, u32)) -> i64 {
    let mut day = crate::interest::days(paid) + PERIOD_DAYS;
    while !is_working_day(day) {
        day += 1;
    }
    day
}

/// German calendar day and second of that day.
fn local_time(utc: i64) -> (i64, i64, bool) {
    let offset = german_offset(utc).unwrap_or(3600);
    let local = utc + offset;
    (local.div_euclid(DAY), local.rem_euclid(DAY), offset == 7200)
}

fn date_of(day: i64) -> (i32, u32, u32) {
    valid_date(&crate::interest::iso(day)).unwrap_or((1970, 1, 1))
}

fn clock(seconds: i64) -> String {
    format!(
        "{:02}:{:02}:{:02}",
        seconds / 3600,
        seconds / 60 % 60,
        seconds % 60
    )
}

fn iso_time(utc: i64) -> String {
    format!(
        "{}T{}Z",
        crate::interest::iso(utc.div_euclid(DAY)),
        clock(utc.rem_euclid(DAY))
    )
}

/// The time of receipt in German time, for people.
fn received_text(utc: i64, lang: Lang) -> String {
    let (day, seconds, summer) = local_time(utc);
    let time = clock(seconds);
    match lang {
        Lang::De => format!(
            "{}, {time} Uhr ({})",
            crate::einvoice::german_date(date_of(day)),
            if summer { "MESZ" } else { "MEZ" }
        ),
        Lang::En => format!(
            "{}, {time} ({})",
            crate::interest::iso(day),
            if summer { "CEST" } else { "CET" }
        ),
    }
}

fn status_text(outcome: &Outcome, lang: Lang) -> String {
    match outcome {
        Outcome::Refunded { cents, complete } => {
            let amount = cents
                .map(|c| {
                    let money = crate::einvoice::money(i128::from(c));
                    lang.pick(" von ", " of ").to_string() + &money + "\u{a0}€"
                })
                .unwrap_or_default();
            let mut text = match lang {
                Lang::De => format!("Die Erstattung des vollen Betrags{amount} auf dein ursprüngliches Zahlungsmittel ist veranlasst."),
                Lang::En => format!("The refund of the full amount{amount} to your original payment method has been started."),
            };
            if *complete {
                text.push_str(lang.pick(
                    " Die Laufzeit aus dieser Zahlung ist beendet.",
                    " The access period of this payment has ended.",
                ));
            }
            text
        }
        Outcome::Open => lang
            .pick(
                "Dein Widerruf ist erfasst. Die Erstattung des vollen Betrags ist noch offen. Wir erledigen sie, du musst nichts weiter tun.",
                "Your withdrawal is recorded. The refund of the full amount is still open. We will take care of it; you do not have to do anything else.",
            )
            .to_string(),
        Outcome::Manual => lang
            .pick(
                "Dein Widerruf ist erfasst. Wir prüfen ihn und erstatten den vollen Betrag auf das ursprüngliche Zahlungsmittel. Du musst nichts weiter tun.",
                "Your withdrawal is recorded. We will check it and refund the full amount to the original payment method. You do not have to do anything else.",
            )
            .to_string(),
    }
}

fn declaration(name: &str, reference: &str, paid: Option<(i32, u32, u32)>, lang: Lang) -> String {
    let what = if reference.starts_with("pk_") {
        format!("Token {reference}")
    } else {
        let mut what = format!("{} {reference}", lang.pick("Zahlungs-ID", "payment ID"));
        if let Some(paid) = paid {
            let date = match lang {
                Lang::De => crate::einvoice::german_date(paid),
                Lang::En => crate::interest::iso(crate::interest::days(paid)),
            };
            what += &format!(", {} {date}", lang.pick("Zahlung vom", "paid on"));
        }
        what
    };
    match lang {
        Lang::De => format!("Hiermit widerrufe ich, {name}, den Vertrag über den Kauf eines Zugangs zu digitalrechnung.jetzt ({what})."),
        Lang::En => format!("I, {name}, hereby withdraw from the contract for the purchase of access to digitalrechnung.jetzt ({what})."),
    }
}

/// Content of the PDF; the seller of the receipts, or maltina.pro.
fn data(confirmation: &Confirmation, received: i64, lang: Lang) -> Value {
    let seller = config::get().receipt.as_ref();
    let (name, street, city) = seller.map_or(
        (
            "maltina.pro UG (haftungsbeschränkt)",
            "Erkrather Str. 401",
            "40231 Düsseldorf",
        ),
        |s| (&s.name, &s.street, &s.city),
    );
    let date = date_of(local_time(received).0);
    json!({
        "doc": {
            "kind": "withdrawal",
            "number": "",
            "dateText": crate::einvoice::german_date(date),
            "year": date.0,
            "month": date.1,
            "day": date.2,
            "intro": "",
            "closing": "",
            // The shared layout defines an address field; this document never prints it
            "recipient": { "name": "", "address": "", "city": "" },
            "withdrawal": {
                "reference": escape(&confirmation.reference),
                "received": escape(&confirmation.received_text),
                "declaration": escape(&confirmation.declaration),
                "status": escape(&confirmation.status_text),
            },
        },
        "settings": {
            "sender": {
                "name": escape(name),
                "address": escape(street),
                "city": escape(city),
                "email": CONTACT,
                "phone": "",
            },
            "bank": {},
            "accentColor": "#241259",
            "design": "classic",
            "locale": lang.pick("de-de", "en-de"),
            "font": FONTS[0],
            "footer": "",
            "footerMode": "free",
            "watermark": "",
        },
    })
}

/// The answer to a withdrawal. It never fails: the declaration has been received at this point.
async fn confirm(
    reference: String,
    received: i64,
    declaration: String,
    outcome: Outcome,
    lang: Lang,
) -> Response {
    let file = lang.pick("widerruf-eingangsbestaetigung", "withdrawal-confirmation");
    let mut confirmation = Confirmation {
        file_name: format!("{file}-{reference}.pdf"),
        received_at: iso_time(received),
        received_text: received_text(received, lang),
        status: match outcome {
            Outcome::Refunded { .. } => "refunded",
            Outcome::Open | Outcome::Manual => "open",
        },
        status_text: status_text(&outcome, lang),
        declaration,
        reference,
        pdf: None,
    };
    let content = data(&confirmation, received, lang);
    match crate::render_pdf(TEMPLATE, content, Vec::new()).await {
        Ok(pdf) => confirmation.pdf = Some(STANDARD.encode(pdf)),
        // Only the code: details of a render error could quote the name
        Err(e) => tracing::error!(event = "withdrawal_pdf_failed", error = e.code),
    }
    ([(header::CACHE_CONTROL, "no-store")], Json(confirmation)).into_response()
}

async fn payment(payment_id: &str) -> Result<Value, ApiError> {
    mollie::call_ok(Method::GET, &format!("/payments/{payment_id}"), None, None).await
}

fn amount_of(payment: &Value) -> Option<i64> {
    str_at(payment, &["amount", "value"]).and_then(cents_of)
}

/// Payments and their state, newest first.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    payment_id: String,
    date: String,
    /// Last day of the withdrawal period
    until: String,
    /// `"2.90"`; `null` if Mollie could not be asked
    amount: Option<String>,
    currency: Option<String>,
    /// `null`, `refunded` or `open`
    withdrawn: Option<&'static str>,
}

fn state_of(record: &store::Withdrawal) -> &'static str {
    let refund_open = record.todo == "manual" || record.todo.contains("refund");
    if record.status != "open" || !refund_open {
        "refunded"
    } else {
        "open"
    }
}

/// `GET /v1/withdrawals`: the payments of this token that can still be withdrawn (or were).
pub async fn list(Extension(client): Extension<Client>) -> Result<Response, ApiError> {
    limit(format!("withdrawal:{}", client.id), PER_TOKEN_PER_MINUTE).await?;
    let today = local_time(store::now() as i64).0;
    let mut candidates = Vec::new();
    for (payment_id, paid_at) in store::payments(&client.id).await.map_err(unavailable)? {
        let Some(paid) = german_day(&paid_at) else {
            continue;
        };
        let until = last_day(paid);
        if today > until {
            continue;
        }
        let record = store::withdrawal(&payment_id).await.map_err(unavailable)?;
        let payment = payment(&payment_id).await.ok();
        let field = |name| {
            payment
                .as_ref()
                .and_then(|p| str_at(p, &["amount", name]))
                .map(str::to_string)
        };
        candidates.push(Candidate {
            date: crate::interest::iso(crate::interest::days(paid)),
            until: crate::interest::iso(until),
            amount: field("value"),
            currency: field("currency"),
            withdrawn: record.filter(|w| w.claimed).map(|w| state_of(&w)),
            payment_id,
        });
    }
    Ok((
        [(header::CACHE_CONTROL, "no-store")],
        Json(json!({ "payments": candidates })),
    )
        .into_response())
}

/// Removes the unused time of the payment from the token. What other payments paid for is kept; a token
/// without paid time left (the grace days of a charge do not count) is blocked.
async fn shorten_token(token_id: &str, payment_id: &str, payment: &Value) -> Result<(), ApiError> {
    let recurring = str_at(payment, &["sequenceType"]) == Some("recurring");
    let recorded = store::has_term(token_id, payment_id)
        .await
        .map_err(unavailable)?;
    let unrecorded_secs = if recorded {
        0
    } else if recurring {
        // Before terms were recorded, a charge could add less than its term: the operator decides
        return Err(mollie::upstream("the term added by the charge is unknown"));
    } else {
        // A purchase always added its full term
        let metadata = crate::receipt::metadata_of(payment).await?;
        let days = mollie::days_at(&metadata, &["days"])
            .ok_or_else(|| mollie::upstream("the payment has no term"))?;
        days * DAY as u64
    };
    store::withdraw_term(token_id, payment_id, unrecorded_secs, recurring)
        .await
        .map_err(unavailable)?;
    Ok(())
}

/// Refunds what was paid and not yet returned. Mollie refuses a second refund with the same key.
async fn refund(payment_id: &str, payment: &Value) -> Result<(), ApiError> {
    let returned = |field: &str| {
        payment
            .get(field)
            .filter(|a| !a.is_null())
            .and_then(|a| str_at(a, &["value"]))
            .and_then(cents_of)
            .unwrap_or(0)
    };
    // A chargeback has already returned money in another way: the operator checks it
    if returned("amountChargedBack") != 0 {
        return Err(mollie::upstream("the payment has a chargeback"));
    }
    let currency =
        str_at(payment, &["amount", "currency"]).ok_or_else(|| mollie::upstream("no currency"))?;
    let paid = amount_of(payment).ok_or_else(|| mollie::upstream("no amount"))?;
    let rest = paid - returned("amountRefunded");
    if rest <= 0 {
        return Ok(());
    }
    let value = format!("{}.{:02}", rest / 100, rest % 100);
    mollie::call_ok(
        Method::POST,
        &format!("/payments/{payment_id}/refunds"),
        Some(json!({
            "amount": { "currency": currency, "value": value },
            "description": format!("digitalrechnung.jetzt: Widerruf {payment_id}"),
        })),
        Some(&format!("pdfcraft-withdrawal-{payment_id}")),
    )
    .await
    .map(|_| ())
}

/// Removes a finished step and saves what is left, so that the record stays right if the process
/// stops in between. The final state is written by `execute`.
async fn step_done(payment_id: &str, todo: &mut Vec<&str>, step: &str) {
    todo.retain(|open| *open != step);
    if !todo.is_empty() {
        let _ = store::set_withdrawal(payment_id, "open", &todo.join(",")).await;
    }
}

/// Carries out a withdrawal this request has claimed. Whatever fails is left to the operator.
async fn execute(token_id: &str, payment_id: &str) -> Outcome {
    let mut todo = vec!["refund", "token", "subscription"];
    let mut cents = None;
    if let Ok(payment) = payment(payment_id).await {
        cents = amount_of(&payment);
        // Before the refund: the contract ends even if the money has to be sent by hand
        let shortened = shorten_token(token_id, payment_id, &payment).await.is_ok();
        if shortened {
            step_done(payment_id, &mut todo, "token").await;
        }
        let ended = mollie::end_subscription_of(token_id, &payment).await;
        // Another subscription of the token goes on, but may have to start earlier now
        if ended.is_ok()
            && mollie::move_subscription_start(token_id, shortened)
                .await
                .is_ok()
        {
            step_done(payment_id, &mut todo, "subscription").await;
        }
        if refund(payment_id, &payment).await.is_ok() {
            step_done(payment_id, &mut todo, "refund").await;
        }
    }
    let refunded = !todo.contains(&"refund");
    crate::metrics::mollie_event("refund", if refunded { "ok" } else { "error" });
    let status = if todo.is_empty() { "refunded" } else { "open" };
    if !todo.is_empty() {
        tracing::warn!(event = "withdrawal_incomplete", payment_id, todo = %todo.join(","));
    }
    // On failure the record stays open with everything to do, and the operator sees it
    if store::set_withdrawal(payment_id, status, &todo.join(","))
        .await
        .is_err()
    {
        tracing::error!(event = "withdrawal_not_updated", payment_id);
    }
    if refunded {
        Outcome::Refunded {
            cents,
            complete: todo.is_empty(),
        }
    } else {
        Outcome::Open
    }
}

/// Takes over the refund of the payment and carries it out; returns the time of receipt.
async fn claim_and_execute(
    token_id: String,
    payment_id: String,
) -> Result<(i64, Outcome), ApiError> {
    let claimed = store::claim_withdrawal(&payment_id, "token", "refund,token,subscription")
        .await
        .map_err(unavailable)?;
    let received = store::withdrawal(&payment_id)
        .await
        .ok()
        .flatten()
        .map_or_else(|| store::now() as i64, |w| w.received as i64);
    let outcome = if claimed {
        tracing::info!(
            event = "withdrawal_received",
            reference = %payment_id,
            automatic = true
        );
        execute(&token_id, &payment_id).await
    } else {
        // A parallel request is carrying it out
        Outcome::Open
    };
    Ok((received, outcome))
}

/// `POST /v1/withdrawals`: withdraws a payment of the calling token.
pub async fn create(
    Extension(client): Extension<Client>,
    body: Result<Json<TokenRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    let Json(request) = body.map_err(invalid_body)?;
    let name = check_name(&request.name)?;
    limit(format!("withdrawal:{}", client.id), PER_TOKEN_PER_MINUTE).await?;
    let payment_id = request.payment_id.as_str();
    // The same answer for foreign and unknown ids: the id alone gives no access
    let paid = store::payments(&client.id)
        .await
        .map_err(unavailable)?
        .into_iter()
        .find(|(id, _)| id == payment_id && mollie::valid_payment_id(id))
        .and_then(|(_, paid_at)| german_day(&paid_at))
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "unknown_payment",
                "no payment with this id for this token",
            )
        })?;

    let record = store::withdrawal(payment_id).await.map_err(unavailable)?;
    let (received, outcome) = match record.filter(|w| w.claimed) {
        // Declared before (double click, second tab): confirmed again, nothing else happens
        Some(record) => {
            let outcome = if state_of(&record) == "refunded" {
                Outcome::Refunded {
                    cents: None,
                    complete: record.todo.is_empty(),
                }
            } else {
                Outcome::Open
            };
            (record.received as i64, outcome)
        }
        None => {
            if local_time(store::now() as i64).0 > last_day(paid) {
                return Err(ApiError::new(
                    StatusCode::CONFLICT,
                    "withdrawal_period_over",
                    format!("the withdrawal period has passed; write to {CONTACT}"),
                ));
            }
            // In its own task: a client that goes away must not stop the steps halfway
            tokio::spawn(claim_and_execute(client.id.clone(), payment_id.to_string()))
                .await
                .map_err(|_| crate::v1::store_unavailable())??
        }
    };
    let declaration = declaration(name, payment_id, Some(paid), request.lang);
    Ok(confirm(
        payment_id.to_string(),
        received,
        declaration,
        outcome,
        request.lang,
    )
    .await)
}

/// `POST /v1/withdrawals/manual`: records a withdrawal without a token for the operator.
pub async fn manual(
    body: Result<Json<ManualRequest>, JsonRejection>,
) -> Result<Response, ApiError> {
    ensure_enabled()?;
    let Json(request) = body.map_err(invalid_body)?;
    let name = check_name(&request.name)?;
    let reference = manual_reference(&request.reference).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "invalid_reference",
            "give the payment ID (tr_…) or the start of the token (pk_<id>)",
        )
    })?;
    limit("manual-withdrawals".into(), MANUAL_PER_MINUTE).await?;
    let open = store::withdrawal(&reference)
        .await
        .map_err(unavailable)?
        .is_some_and(|w| w.status == "open");
    if !open && store::open_withdrawals().await.map_err(unavailable)?.len() >= MAX_OPEN {
        return Err(ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "withdrawal_limit",
            format!("please send your withdrawal to {CONTACT}"),
        ));
    }
    let received = store::now() as i64;
    // A token id can be withdrawn again for a later purchase
    if store::record_withdrawal(&reference, reference.starts_with("pk_"))
        .await
        .map_err(unavailable)?
    {
        tracing::info!(event = "withdrawal_received", reference = %reference, automatic = false);
    }
    let declaration = declaration(name, &reference, None, request.lang);
    Ok(confirm(
        reference,
        received,
        declaration,
        Outcome::Manual,
        request.lang,
    )
    .await)
}

fn cli_failed<T>(_: store::Unavailable) -> T {
    store::die("could not read or write Valkey", 1)
}

const USAGE: &str = "usage: pdfcraft-backend withdrawals <list | done <tr_… | pk_<id>>>";

/// `withdrawals list` and `withdrawals done <id>` for the operator. Returns false for other commands.
pub async fn run_cli(args: &[String]) -> bool {
    if args.first().map(String::as_str) != Some("withdrawals") {
        return false;
    }
    store::init().await;
    if !store::is_configured() {
        store::die("VALKEY_URL must be set and reachable", 2);
    }
    match args.get(1).map(String::as_str) {
        Some("list") => {
            let open = store::open_withdrawals().await.unwrap_or_else(cli_failed);
            if open.is_empty() {
                println!("No open withdrawals.");
            } else {
                println!("reference\treceived\tto do");
                for w in open {
                    println!(
                        "{}\t{}\t{}",
                        w.reference,
                        iso_time(w.received as i64),
                        w.todo
                    );
                }
                println!("Refund the full amount in the Mollie dashboard, end a running subscription and revoke or shorten the token, then run `withdrawals done <reference>`.");
            }
        }
        Some("done") => {
            let Some(reference) = args.get(2).and_then(|a| manual_reference(a)) else {
                store::die(USAGE, 2)
            };
            if store::withdrawal(&reference)
                .await
                .unwrap_or_else(cli_failed)
                .is_none()
            {
                store::die(format!("no withdrawal for {reference}"), 1);
            }
            // Claimed, so that the token holder cannot trigger another refund
            store::claim_withdrawal(&reference, "operator", "")
                .await
                .unwrap_or_else(cli_failed);
            store::set_withdrawal(&reference, "done", "")
                .await
                .unwrap_or_else(cli_failed);
            println!("Withdrawal {reference} marked as done.");
        }
        _ => store::die(USAGE, 2),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(iso: &str) -> i64 {
        crate::interest::days(valid_date(iso).unwrap())
    }

    #[test]
    fn period_ends_after_14_days_on_a_working_day() {
        for (paid, last) in [
            // Tuesday + 14 days
            ("2026-06-02", "2026-06-16"),
            // ends on a Saturday: Monday
            ("2026-06-06", "2026-06-22"),
            // Good Friday 2026 is 3 April, Easter Monday 6 April
            ("2026-03-20", "2026-04-07"),
            // Christmas and the weekend after it
            ("2026-12-11", "2026-12-28"),
            // Ascension 2027 is 6 May
            ("2027-04-22", "2027-05-07"),
            // Buß- und Bettag 2026 is 18 November
            ("2026-11-04", "2026-11-19"),
            // New Year's Day, then a weekend
            ("2026-12-18", "2027-01-04"),
        ] {
            assert_eq!(
                crate::interest::iso(last_day(valid_date(paid).unwrap())),
                last,
                "{paid}"
            );
        }
        for (year, date) in [
            (2024, "2024-03-31"),
            (2025, "2025-04-20"),
            (2027, "2027-03-28"),
        ] {
            assert_eq!(easter(year), day(date), "{year}");
        }
    }

    #[test]
    fn receipt_time_is_given_in_german_time() {
        let at = |iso| crate::receipt::unix_time(iso).unwrap();
        let winter = at("2026-12-31T23:05:09Z");
        assert_eq!(iso_time(winter), "2026-12-31T23:05:09Z");
        assert_eq!(
            received_text(winter, Lang::De),
            "01.01.2027, 00:05:09 Uhr (MEZ)"
        );
        assert_eq!(
            received_text(at("2026-06-30T10:00:00Z"), Lang::En),
            "2026-06-30, 12:00:00 (CEST)"
        );
    }

    #[test]
    fn manual_reference_keeps_no_secret() {
        for (input, reference) in [
            (" tr_WDqYK6vllg ", "tr_WDqYK6vllg"),
            ("pk_0a1b2c", "pk_0a1b2c"),
            ("pk_0a1b2c_deadbeef", "pk_0a1b2c"),
        ] {
            assert_eq!(manual_reference(input).as_deref(), Some(reference));
        }
        for bad in ["", "pk_", "pk_xyz", "pf_0a1b", "tr_", "tr_a/b", "Erika"] {
            assert_eq!(manual_reference(bad), None, "{bad}");
        }
    }

    #[test]
    fn name_is_one_line_without_tokens() {
        assert_eq!(
            check_name("  Erika Mustermann ").ok().unwrap(),
            "Erika Mustermann"
        );
        let long = "a".repeat(NAME_MAX + 1);
        for bad in ["", "   ", "a\nb", "pk_0a_ff", &long] {
            assert_eq!(check_name(bad).err().unwrap().code, "invalid_name", "{bad}");
        }
    }

    #[test]
    fn confirmation_texts() {
        let refunded = Outcome::Refunded {
            cents: Some(290),
            complete: true,
        };
        assert_eq!(
            status_text(&refunded, Lang::De),
            "Die Erstattung des vollen Betrags von 2,90\u{a0}€ auf dein ursprüngliches Zahlungsmittel ist veranlasst. Die Laufzeit aus dieser Zahlung ist beendet."
        );
        assert_eq!(
            declaration("Erika", "tr_abc", Some((2026, 12, 1)), Lang::En),
            "I, Erika, hereby withdraw from the contract for the purchase of access to digitalrechnung.jetzt (payment ID tr_abc, paid on 2026-12-01)."
        );
        assert!(declaration("Erika", "pk_0a", None, Lang::De).contains("(Token pk_0a)"));
    }

    /// The PDF renders with a name that needs escaping, and contains no token.
    #[tokio::test]
    async fn confirmation_pdf_renders() {
        for lang in [Lang::De, Lang::En] {
            let response = confirm(
                "tr_WDqYK6vllg".into(),
                1_798_000_000,
                declaration(
                    r##"Erika "#evil\ Mustermann"##,
                    "tr_WDqYK6vllg",
                    Some((2026, 12, 1)),
                    lang,
                ),
                Outcome::Refunded {
                    cents: Some(290),
                    complete: true,
                },
                lang,
            )
            .await;
            let body = axum::body::to_bytes(response.into_body(), usize::MAX)
                .await
                .unwrap();
            let json: Value = serde_json::from_slice(&body).unwrap();
            let pdf = STANDARD.decode(json["pdf"].as_str().unwrap()).unwrap();
            assert!(pdf.starts_with(b"%PDF"));
            if let Ok(dir) = std::env::var("PDF_OUT") {
                let name = json["fileName"].as_str().unwrap();
                std::fs::write(format!("{dir}/{name}"), pdf).unwrap();
            }
        }
    }
}
