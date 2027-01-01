//! Valkey-backed state (Redis protocol): API tokens and rate limits. Nothing else
//! is stored - no customer names, no invoice data.
//!
//! Token format: `pf_<id>_<secret>` (free) or `pk_<id>_<secret>` (paid). The `id`
//! (12 hex chars) is not secret and identifies the token (e.g. for renewal); only a
//! SHA-256 hash of the secret is stored, in the hash `pdfcraft:token:<id>`:
//! `h` (secret hash), `kind`, `plan`, `limit` (invoices/minute), `until` (unix seconds).
//!
//! Lifetimes: a free token is deleted by Valkey when it expires (`EXPIRE`). A paid
//! token is invalid after `until` but kept for `PAID_TOKEN_RETENTION_DAYS` so it can be
//! renewed by its id, then Valkey deletes it (`EXPIREAT`).
//!
//! Rate limit: one atomic token bucket per token id (`pdfcraft:rl:<id>`, Lua script; static
//! service tokens use `pdfcraft:rl:svc:<id>`). Service tokens themselves are not stored here, see
//! `service_tokens.rs`.

use crate::config;
use redis::{aio::ConnectionManager, cluster_async::ClusterConnection, RedisFuture, Value};
use sha2::{Digest, Sha256};
use std::{
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

const TOKEN_PREFIX: &str = "pdfcraft:token:";
/// Set of all token ids. Replaces `SCAN` (which only covers one node in cluster mode); ids of
/// expired tokens are removed lazily when they are counted.
const TOKEN_INDEX: &str = "pdfcraft:tokens";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Free,
    Paid,
    /// Static token from the configuration (`SERVICE_TOKENS`); never stored in Valkey.
    Service,
}

impl Kind {
    fn as_str(self) -> &'static str {
        self.label()
    }

    /// Stable name used in the store, logs and metric labels.
    pub fn label(self) -> &'static str {
        match self {
            Kind::Free => "free",
            Kind::Paid => "paid",
            Kind::Service => "service",
        }
    }

    fn prefix(self) -> &'static str {
        match self {
            Kind::Free => "pf",
            Kind::Paid => "pk",
            Kind::Service => "ps",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Client {
    pub id: String,
    pub kind: Kind,
    /// Plan name (`free` or a paid plan); bounded set, usable as a metric label.
    pub plan: String,
    /// Invoices per minute for this token.
    pub limit: u32,
    /// Unix time the token was created (`None` for tokens created before this was stored).
    pub created: Option<u64>,
}

pub struct Created {
    pub id: String,
    pub token: String,
    pub valid_until: u64,
}

/// The state store cannot be reached.
#[derive(Debug)]
pub struct Unavailable;

/// A connection to a standalone/replicated Valkey or to a sharded Valkey cluster.
#[derive(Clone)]
pub enum Conn {
    Single(ConnectionManager),
    Cluster(ClusterConnection),
}

impl redis::aio::ConnectionLike for Conn {
    fn req_packed_command<'a>(&'a mut self, cmd: &'a redis::Cmd) -> RedisFuture<'a, Value> {
        match self {
            Conn::Single(c) => c.req_packed_command(cmd),
            Conn::Cluster(c) => c.req_packed_command(cmd),
        }
    }

    fn req_packed_commands<'a>(
        &'a mut self,
        cmd: &'a redis::Pipeline,
        offset: usize,
        count: usize,
    ) -> RedisFuture<'a, Vec<Value>> {
        match self {
            Conn::Single(c) => c.req_packed_commands(cmd, offset, count),
            Conn::Cluster(c) => c.req_packed_commands(cmd, offset, count),
        }
    }

    fn get_db(&self) -> i64 {
        match self {
            Conn::Single(c) => c.get_db(),
            Conn::Cluster(c) => c.get_db(),
        }
    }
}

static VALKEY: OnceLock<Conn> = OnceLock::new();

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

pub fn hash_secret(secret: &str) -> String {
    hex(&Sha256::digest(secret.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn random_hex(len: usize) -> String {
    let mut bytes = vec![0u8; len];
    rand::fill(&mut bytes);
    hex(&bytes)
}

pub(crate) fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    let mut diff = (a.len() != b.len()) as u8;
    for i in 0..a.len().max(b.len()) {
        diff |= a.get(i).copied().unwrap_or(0) ^ b.get(i).copied().unwrap_or(0);
    }
    diff == 0
}

/// `VALKEY_MODE`: `auto` (default) asks the server whether cluster mode is enabled.
async fn connect(url: &str) -> redis::RedisResult<Conn> {
    let mode = config::get().valkey_mode.as_str();
    let mut single = ConnectionManager::new(redis::Client::open(url)?).await?;
    let cluster = match mode {
        "cluster" => true,
        "standalone" => false,
        _ => {
            let info: String = redis::cmd("INFO")
                .arg("cluster")
                .query_async(&mut single)
                .await?;
            info.lines().any(|l| l.trim() == "cluster_enabled:1")
        }
    };
    if !cluster {
        return Ok(Conn::Single(single));
    }
    let client = redis::cluster::ClusterClient::new(vec![url])?;
    Ok(Conn::Cluster(client.get_async_connection().await?))
}

/// Connects to Valkey when `VALKEY_URL` is set. Without it `/v1` answers 503. If Valkey is not
/// reachable yet (pods starting in parallel, DNS), the connection is retried in the background
/// instead of leaving this pod unavailable until it is restarted.
pub async fn init() {
    let Some(url) = config::get().valkey_url.clone() else {
        return;
    };
    match connect(&url).await {
        Ok(m) => {
            let mut c = m.clone();
            let _ = VALKEY.set(m);
            backfill_index(&mut c).await;
        }
        Err(e) => {
            tracing::warn!(event = "valkey_connect_failed", error = %e, "cannot connect to VALKEY_URL; retrying in the background, /v1 answers 503 until then");
            tokio::spawn(async move {
                loop {
                    tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                    match connect(&url).await {
                        Ok(m) => {
                            let mut c = m.clone();
                            let _ = VALKEY.set(m);
                            backfill_index(&mut c).await;
                            tracing::info!(event = "valkey_connected");
                            break;
                        }
                        Err(e) => tracing::warn!(event = "valkey_connect_failed", error = %e),
                    }
                }
            });
        }
    }
}

pub fn is_configured() -> bool {
    VALKEY.get().is_some()
}

fn conn() -> Result<Conn, Unavailable> {
    VALKEY.get().cloned().ok_or(Unavailable)
}

fn unavailable(e: redis::RedisError) -> Unavailable {
    tracing::error!(event = "valkey_error", error = %e);
    crate::metrics::store_error();
    Unavailable
}

/// Splits `pf_<id>_<secret>` / `pk_<id>_<secret>`.
fn parse_token(presented: &str) -> Option<(Kind, &str, &str)> {
    let mut parts = presented.splitn(3, '_');
    let kind = match parts.next()? {
        "pf" => Kind::Free,
        "pk" => Kind::Paid,
        _ => return None,
    };
    let id = parts.next()?;
    let secret = parts.next()?;
    let hex_only =
        |s: &str| !s.is_empty() && s.len() <= 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
    (hex_only(id) && hex_only(secret)).then_some((kind, id, secret))
}

type TokenFields = (
    Option<String>,
    Option<String>,
    Option<u32>,
    Option<u64>,
    Option<String>,
    Option<u64>,
);

/// `Ok(None)` for unknown, expired or malformed tokens.
pub async fn lookup(presented: &str) -> Result<Option<Client>, Unavailable> {
    find(presented, false).await
}

/// Like [`lookup`] for purchased tokens, but also accepts an expired token that is still within its
/// retention period. Only for the receipts.
pub async fn lookup_retained(presented: &str) -> Result<Option<Client>, Unavailable> {
    Ok(find(presented, true)
        .await?
        .filter(|client| client.kind == Kind::Paid))
}

async fn find(presented: &str, allow_expired: bool) -> Result<Option<Client>, Unavailable> {
    let Some((kind, id, secret)) = parse_token(presented) else {
        return Ok(None);
    };
    let mut c = conn()?;
    let (hash, stored_kind, limit, until, plan, created): TokenFields = redis::cmd("HMGET")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .arg(&["h", "kind", "limit", "until", "plan", "created"])
        .query_async(&mut c)
        .await
        .map_err(unavailable)?;
    let (Some(hash), Some(stored_kind), Some(limit), Some(until)) =
        (hash, stored_kind, limit, until)
    else {
        return Ok(None);
    };
    let valid = ct_eq(hash.as_bytes(), hash_secret(secret).as_bytes())
        && stored_kind == kind.as_str()
        && (allow_expired || until > now());
    // The free limit is static configuration, so changing it applies to existing tokens.
    let limit = match kind {
        Kind::Free => config::get().free_rate_limit_per_minute,
        Kind::Paid | Kind::Service => limit.max(1),
    };
    let plan = plan.unwrap_or_else(|| kind.as_str().to_string());
    Ok(valid.then(|| Client {
        id: id.to_string(),
        kind,
        plan,
        limit,
        created,
    }))
}

/// Creates a token valid for `ttl_secs`. The plain token is only returned here.
pub async fn create_token(
    kind: Kind,
    plan: &str,
    limit: u32,
    ttl_secs: u64,
) -> Result<Created, Unavailable> {
    create_token_with(kind, plan, limit, ttl_secs, random_hex(6), random_hex(16)).await
}

/// Like [`create_token`], with a given id and secret (hex), e.g. derived from an Anubis pass.
pub async fn create_token_with(
    kind: Kind,
    plan: &str,
    limit: u32,
    ttl_secs: u64,
    id: String,
    secret: String,
) -> Result<Created, Unavailable> {
    let until = now() + ttl_secs;
    let key = format!("{TOKEN_PREFIX}{id}");
    let mut pipe = redis::pipe();
    pipe.atomic()
        .hset_multiple(
            &key,
            &[
                ("h", hash_secret(&secret)),
                ("kind", kind.as_str().into()),
                ("plan", plan.into()),
                ("limit", limit.to_string()),
                ("until", until.to_string()),
                ("created", now().to_string()),
            ],
        )
        .ignore();
    pipe.cmd("EXPIREAT")
        .arg(&key)
        .arg(expire_at(kind, until))
        .ignore();
    let mut c = conn()?;
    pipe.query_async::<()>(&mut c).await.map_err(unavailable)?;
    index_add(&mut c, &id).await;
    crate::metrics::token_created(kind, plan);
    Ok(Created {
        token: format!("{}_{id}_{secret}", kind.prefix()),
        id,
        valid_until: until,
    })
}

fn expire_at(kind: Kind, until: u64) -> u64 {
    match kind {
        Kind::Free | Kind::Service => until,
        Kind::Paid => until + config::get().paid_retention_days * 86_400,
    }
}

/// Extends a paid token by `ARGV[1]` seconds from its current end (or from now if it already expired),
/// at least to `ARGV[2]` (a subscription charge; 0 otherwise). `ARGV[5]` is the term field of the payment
/// (may be empty): a payment that has one was applied before and changes nothing. `ARGV[6]`/`ARGV[7]`
/// store its date. Returns the end, or 0 if there is no such paid token.
const EXTEND_SCRIPT: &str = r#"
if redis.call('HGET', KEYS[1], 'kind') ~= 'paid' then return 0 end
local ends = tonumber(redis.call('HGET', KEYS[1], 'until')) or 0
if ARGV[5] ~= '' and redis.call('HEXISTS', KEYS[1], ARGV[5]) == 1 then return ends end
local secs, at_least, now = tonumber(ARGV[1]), tonumber(ARGV[2]), tonumber(ARGV[3])
local paid = tonumber(redis.call('HGET', KEYS[1], 'paid'))
if not paid then
  -- From before the paid time was recorded: what a charge finds left within the grace days is grace
  local only_grace = at_least > 0 and ends <= at_least - secs
  paid = only_grace and now or ends
end
local from = math.max(paid, now)
local new_end = math.max(math.max(ends, now) + secs, at_least)
redis.call('HSET', KEYS[1], 'until', new_end, 'paid', from + secs)
if at_least > 0 then redis.call('HSET', KEYS[1], 'charged', at_least) end
if ARGV[5] ~= '' then
  redis.call('HSET', KEYS[1], ARGV[5], string.format('%d %d', from, from + secs), ARGV[6], ARGV[7])
end
redis.call('EXPIREAT', KEYS[1], new_end + tonumber(ARGV[4]))
return new_end
"#;

/// A paid Mollie payment: its id and `paidAt`.
#[derive(Clone, Copy)]
pub struct Payment<'a> {
    pub id: &'a str,
    pub paid_at: &'a str,
}

async fn extend(
    id: &str,
    add_secs: u64,
    at_least: u64,
    payment: Option<Payment<'_>>,
) -> Result<Option<u64>, Unavailable> {
    if parse_token(&format!("pk_{id}_00")).is_none() {
        return Ok(None);
    }
    let new_until: u64 = redis::Script::new(EXTEND_SCRIPT)
        .key(format!("{TOKEN_PREFIX}{id}"))
        .arg(add_secs)
        .arg(at_least)
        .arg(now())
        .arg(config::get().paid_retention_days * 86_400)
        .arg(payment.map_or_else(String::new, |p| format!("{TERM_FIELD}{}", p.id)))
        .arg(payment.map_or_else(String::new, |p| format!("{PAYMENT_FIELD}{}", p.id)))
        .arg(payment.map_or("", |p| p.paid_at))
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok((new_until != 0).then_some(new_until))
}

/// Extends a paid token by `add_secs` (from its current end, or from now if it already
/// expired). Returns the new end, or `None` if the id is unknown (e.g. past retention). The same
/// payment never extends a token twice.
pub async fn extend_paid_token(
    id: &str,
    add_secs: u64,
    payment: Option<Payment<'_>>,
) -> Result<Option<u64>, Unavailable> {
    extend(id, add_secs, 0, payment).await
}

/// Valid end of the token `pf_<id>_<secret>` (unix seconds) if it still exists and the secret
/// matches; `None` if it was revoked, expired or never existed.
pub async fn valid_until_of(presented: &str) -> Result<Option<u64>, Unavailable> {
    match lookup(presented).await? {
        Some(client) => token_until(&client.id).await,
        None => Ok(None),
    }
}

/// End of a token (unix seconds), also for an expired one still in retention.
pub async fn token_until(id: &str) -> Result<Option<u64>, Unavailable> {
    redis::cmd("HGET")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .arg("until")
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// True if `id` names an existing paid token (also an expired one still in retention).
pub async fn paid_token_exists(id: &str) -> Result<bool, Unavailable> {
    if parse_token(&format!("pk_{id}_00")).is_none() {
        return Ok(false);
    }
    let kind: Option<String> = redis::cmd("HGET")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .arg("kind")
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok(kind.as_deref() == Some("paid"))
}

/// Extends a paid token for a subscription charge: by `add_secs` like any other payment, but at least
/// to `at_least` (the period from now plus the grace days). Time that was still left is kept, and the
/// grace days do not add up over the charges.
pub async fn extend_paid_token_by_charge(
    id: &str,
    add_secs: u64,
    at_least: u64,
    payment: Payment<'_>,
) -> Result<Option<u64>, Unavailable> {
    extend(id, add_secs, at_least, Some(payment)).await
}

/// Takes the unused time of a payment (term field `ARGV[1]`) from a paid token; the terms after it move
/// forward. A payment without a recorded term (`ARGV[2]` = its length in seconds) counts as the one
/// before the first recorded term. The time a subscription charge gave as grace goes with the charge
/// (`ARGV[4]` = 1), otherwise it stays. A token without paid time left ends now.
const WITHDRAW_SCRIPT: &str = r#"
if redis.call('HGET', KEYS[1], 'kind') ~= 'paid' then return 0 end
local ends = tonumber(redis.call('HGET', KEYS[1], 'until')) or 0
local paid = tonumber(redis.call('HGET', KEYS[1], 'paid')) or ends
local now, charge = tonumber(ARGV[3]), ARGV[4] == '1'
local function term(value)
  local from, to = string.match(value or '', '^(%d+) (%d+)$')
  return tonumber(from), tonumber(to)
end
local others, first = {}, paid
local fields = redis.call('HGETALL', KEYS[1])
for i = 1, #fields, 2 do
  if string.sub(fields[i], 1, #ARGV[6]) == ARGV[6] and fields[i] ~= ARGV[1] then
    local from, to = term(fields[i + 1])
    if from and to > from then
      others[#others + 1] = { fields[i], from, to }
      first = math.min(first, from)
    end
  end
end
local from, to = term(redis.call('HGET', KEYS[1], ARGV[1]) or '')
if not from then from, to = first - tonumber(ARGV[2]), first end
redis.call('HSET', KEYS[1], ARGV[1], '0 0')
local unused = math.max(to - math.max(from, now), 0)
if ends <= now or (unused == 0 and not charge) then return ends end
for _, other in ipairs(others) do
  if other[2] >= to then
    redis.call('HSET', KEYS[1], other[1], string.format('%d %d', other[2] - unused, other[3] - unused))
  end
end
paid = paid - unused
local new_end = paid
if charge or paid <= now then
  redis.call('HDEL', KEYS[1], 'charged')
else
  new_end = math.max(paid, math.min(tonumber(redis.call('HGET', KEYS[1], 'charged')) or 0, ends))
end
if paid <= now then new_end = now end
redis.call('HSET', KEYS[1], 'until', new_end, 'paid', paid)
redis.call('EXPIREAT', KEYS[1], new_end + tonumber(ARGV[5]))
return new_end
"#;

/// Removes the unused time of a payment from a token (withdrawal). `unrecorded_secs` is the full term of
/// a payment from before the terms were recorded (0 otherwise). A token without paid time left ends now:
/// it no longer works, but is kept for the usual retention (receipts).
pub async fn withdraw_term(
    id: &str,
    payment_id: &str,
    unrecorded_secs: u64,
    charge: bool,
) -> Result<Option<u64>, Unavailable> {
    if parse_token(&format!("pk_{id}_00")).is_none() {
        return Ok(None);
    }
    let new_until: u64 = redis::Script::new(WITHDRAW_SCRIPT)
        .key(format!("{TOKEN_PREFIX}{id}"))
        .arg(format!("{TERM_FIELD}{payment_id}"))
        .arg(unrecorded_secs)
        .arg(now())
        .arg(u8::from(charge))
        .arg(config::get().paid_retention_days * 86_400)
        .arg(TERM_FIELD)
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok((new_until != 0).then_some(new_until))
}

/// Hash fields of a paid token per Mollie payment: `r:<payment id>` = the payment date,
/// `t:<payment id>` = the time it paid for, as `<from> <to>` in unix seconds (`0 0` once withdrawn).
/// The terms follow each other. For the token: `paid` = end of the paid time, `charged` = where the last
/// subscription charge keeps the token valid to, including the grace days; `until` = the actual end.
const PAYMENT_FIELD: &str = "r:";
const TERM_FIELD: &str = "t:";
const ADD_PAYMENT_SCRIPT: &str = r#"
if redis.call('HGET', KEYS[1], 'kind') ~= 'paid' then return 0 end
redis.call('HSET', KEYS[1], ARGV[1], ARGV[2])
if tonumber(ARGV[4]) > 0 then
  local ends = tonumber(redis.call('HGET', KEYS[1], 'until'))
  redis.call('HSETNX', KEYS[1], ARGV[3], string.format('%d %d', ends - tonumber(ARGV[4]), ends))
  redis.call('HSET', KEYS[1], 'paid', ends)
end
return 1
"#;

/// Remembers the payment a paid token was just created with (for its receipts and withdrawal), with its
/// term. The entry is part of the token, so it has the same retention and is removed with it. `false` if
/// there is no such paid token.
pub async fn add_payment(
    id: &str,
    payment: Payment<'_>,
    term_secs: u64,
) -> Result<bool, Unavailable> {
    if parse_token(&format!("pk_{id}_00")).is_none() {
        return Ok(false);
    }
    let added: i64 = redis::Script::new(ADD_PAYMENT_SCRIPT)
        .key(format!("{TOKEN_PREFIX}{id}"))
        .arg(format!("{PAYMENT_FIELD}{}", payment.id))
        .arg(payment.paid_at)
        .arg(format!("{TERM_FIELD}{}", payment.id))
        .arg(term_secs)
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok(added == 1)
}

/// Whether the time the payment paid for is recorded (not for payments from before this was tracked).
pub async fn has_term(id: &str, payment_id: &str) -> Result<bool, Unavailable> {
    redis::cmd("HEXISTS")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .arg(format!("{TERM_FIELD}{payment_id}"))
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// Payments of a token as `(payment id, payment date)`, newest first.
pub async fn payments(id: &str) -> Result<Vec<(String, String)>, Unavailable> {
    let fields: Vec<(String, String)> = redis::cmd("HGETALL")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    let mut payments: Vec<(String, String)> = fields
        .into_iter()
        .filter_map(|(field, paid_at)| {
            let payment_id = field.strip_prefix(PAYMENT_FIELD)?;
            Some((payment_id.to_string(), paid_at))
        })
        .collect();
    payments.sort_by(|a, b| (&b.1, &b.0).cmp(&(&a.1, &a.0)));
    Ok(payments)
}

/// Whether `payment_id` is a payment of the token `id`.
pub async fn has_payment(id: &str, payment_id: &str) -> Result<bool, Unavailable> {
    redis::cmd("HEXISTS")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .arg(format!("{PAYMENT_FIELD}{payment_id}"))
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

// Withdrawals (§ 356a BGB): a hash per payment id or token id with the time of receipt and the state,
// and a set of the open ones. No name or contact data. Every script touches one key (cluster).
const WITHDRAWAL_PREFIX: &str = "pdfcraft:withdrawal:";
const OPEN_WITHDRAWALS: &str = "pdfcraft:withdrawals:open";

/// `claim` is set once per payment by the automatic refund (or by the operator): a payment is never
/// refunded twice. ARGV: time of receipt, claim, todo.
const CLAIM_WITHDRAWAL_SCRIPT: &str = r#"
redis.call('HSETNX', KEYS[1], 'received', ARGV[1])
if redis.call('HSETNX', KEYS[1], 'claim', ARGV[2]) == 0 then return 0 end
redis.call('HSET', KEYS[1], 'status', 'open', 'todo', ARGV[3])
redis.call('PERSIST', KEYS[1])
return 1
"#;

/// A withdrawal without a token is only recorded. An existing record is kept, except that a closed one
/// is opened again if `ARGV[2]` is 1 (a token id can be withdrawn again for a later purchase).
const RECORD_WITHDRAWAL_SCRIPT: &str = r#"
if redis.call('HSETNX', KEYS[1], 'received', ARGV[1]) == 0 then
  if ARGV[2] == '0' or redis.call('HGET', KEYS[1], 'status') == 'open' then return 0 end
  redis.call('HSET', KEYS[1], 'received', ARGV[1])
end
redis.call('HSET', KEYS[1], 'status', 'open', 'todo', 'manual')
redis.call('PERSIST', KEYS[1])
return 1
"#;

#[derive(Debug)]
pub struct Withdrawal {
    /// Payment id (`tr_…`) or token id (`pk_<id>`)
    pub reference: String,
    pub received: u64,
    /// `open`, `refunded` or `done` (by the operator)
    pub status: String,
    /// What is left for the operator: `manual` or a list of `refund`, `token`, `subscription`
    pub todo: String,
    pub claimed: bool,
}

pub async fn withdrawal(reference: &str) -> Result<Option<Withdrawal>, Unavailable> {
    let (received, status, todo, claim): (
        Option<u64>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = redis::cmd("HMGET")
        .arg(format!("{WITHDRAWAL_PREFIX}{reference}"))
        .arg(&["received", "status", "todo", "claim"])
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok(received.map(|received| Withdrawal {
        reference: reference.to_string(),
        received,
        status: status.unwrap_or_else(|| "open".into()),
        todo: todo.unwrap_or_default(),
        claimed: claim.is_some(),
    }))
}

/// Whether the refund of this payment has been taken over by a withdrawal.
pub async fn is_withdrawn(payment_id: &str) -> Result<bool, Unavailable> {
    redis::cmd("HEXISTS")
        .arg(format!("{WITHDRAWAL_PREFIX}{payment_id}"))
        .arg("claim")
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// Adds to the set of open withdrawals. Writers do this before the record is written (nothing is
/// missed if the process stops) and again afterwards (`remove_open` may have run in between).
async fn add_open(reference: &str) -> Result<(), Unavailable> {
    redis::cmd("SADD")
        .arg(OPEN_WITHDRAWALS)
        .arg(reference)
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// Drops a reference without an open record from the set, and adds it again if a withdrawal was
/// recorded meanwhile.
async fn remove_open(reference: &str) -> Result<(), Unavailable> {
    redis::cmd("SREM")
        .arg(OPEN_WITHDRAWALS)
        .arg(reference)
        .query_async::<()>(&mut conn()?)
        .await
        .map_err(unavailable)?;
    if withdrawal(reference)
        .await?
        .is_some_and(|w| w.status == "open")
    {
        add_open(reference).await?;
    }
    Ok(())
}

/// True if this call took over the refund of the payment.
pub async fn claim_withdrawal(
    reference: &str,
    claim: &str,
    todo: &str,
) -> Result<bool, Unavailable> {
    add_open(reference).await?;
    let claimed: i64 = redis::Script::new(CLAIM_WITHDRAWAL_SCRIPT)
        .key(format!("{WITHDRAWAL_PREFIX}{reference}"))
        .arg(now())
        .arg(claim)
        .arg(todo)
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    if claimed == 1 {
        add_open(reference).await?;
    }
    Ok(claimed == 1)
}

/// Records a withdrawal for the operator. False if it was already recorded.
pub async fn record_withdrawal(reference: &str, reopen: bool) -> Result<bool, Unavailable> {
    add_open(reference).await?;
    let recorded: i64 = redis::Script::new(RECORD_WITHDRAWAL_SCRIPT)
        .key(format!("{WITHDRAWAL_PREFIX}{reference}"))
        .arg(now())
        .arg(u8::from(reopen))
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    if recorded == 1 {
        add_open(reference).await?;
    }
    Ok(recorded == 1)
}

/// Stores the new state. Open records are kept until they are done, others for the token retention
/// (at least 30 days, longer than payments are accepted by the webhook).
pub async fn set_withdrawal(reference: &str, status: &str, todo: &str) -> Result<(), Unavailable> {
    let key = format!("{WITHDRAWAL_PREFIX}{reference}");
    let mut c = conn()?;
    redis::cmd("HSET")
        .arg(&key)
        .arg(&["status", status, "todo", todo])
        .query_async::<()>(&mut c)
        .await
        .map_err(unavailable)?;
    if status == "open" {
        return Ok(());
    }
    redis::cmd("EXPIRE")
        .arg(&key)
        .arg(config::get().paid_retention_days.max(30) * 86_400)
        .query_async::<()>(&mut c)
        .await
        .map_err(unavailable)?;
    remove_open(reference).await
}

/// All open withdrawals, oldest first.
pub async fn open_withdrawals() -> Result<Vec<Withdrawal>, Unavailable> {
    let references: Vec<String> = redis::cmd("SMEMBERS")
        .arg(OPEN_WITHDRAWALS)
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    let mut open = Vec::new();
    for reference in references {
        match withdrawal(&reference).await? {
            Some(w) if w.status == "open" => open.push(w),
            _ => remove_open(&reference).await?,
        }
    }
    open.sort_by(|a, b| (a.received, &a.reference).cmp(&(b.received, &b.reference)));
    Ok(open)
}

/// Stores a short-lived value (used for one-time token hand-over after a purchase).
pub async fn put(key: &str, value: &str, ttl_secs: u64) -> Result<(), Unavailable> {
    redis::cmd("SET")
        .arg(key)
        .arg(value)
        .arg("EX")
        .arg(ttl_secs.max(1))
        .query_async::<()>(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// Reads and deletes a value in one step.
pub async fn take_value(key: &str) -> Result<Option<String>, Unavailable> {
    redis::cmd("GETDEL")
        .arg(key)
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

pub async fn get_value(key: &str) -> Result<Option<String>, Unavailable> {
    redis::cmd("GET")
        .arg(key)
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// Keeps an existing key for another `ttl_secs`.
pub async fn keep(key: &str, ttl_secs: u64) -> Result<(), Unavailable> {
    redis::cmd("EXPIRE")
        .arg(key)
        .arg(ttl_secs)
        .query_async::<()>(&mut conn()?)
        .await
        .map_err(unavailable)
}

pub async fn delete_key(key: &str) -> Result<(), Unavailable> {
    redis::cmd("DEL")
        .arg(key)
        .query_async::<()>(&mut conn()?)
        .await
        .map_err(unavailable)
}

/// `SET key NX EX ttl`: true if the marker was newly set, false if it already existed.
pub async fn mark_once(key: &str, ttl_secs: u64) -> Result<bool, Unavailable> {
    let set: Option<String> = redis::cmd("SET")
        .arg(key)
        .arg(1)
        .arg("NX")
        .arg("EX")
        .arg(ttl_secs.max(1))
        .query_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok(set.is_some())
}

/// State of a job that must run once.
#[derive(Debug, PartialEq)]
pub enum Job {
    /// This call runs it, then calls `finish_job` (or deletes the key if it failed).
    Started,
    /// Another call is running it, or was interrupted less than the time limit ago.
    Running,
    Done,
}

/// Starts the job `key`. If its process dies, it can be started again after `limit_secs`.
pub async fn start_job(key: &str, limit_secs: u64) -> Result<Job, Unavailable> {
    let mut c = conn()?;
    let set: Option<String> = redis::cmd("SET")
        .arg(key)
        .arg("running")
        .arg("NX")
        .arg("EX")
        .arg(limit_secs)
        .query_async(&mut c)
        .await
        .map_err(unavailable)?;
    if set.is_some() {
        return Ok(Job::Started);
    }
    Ok(match get_value(key).await?.as_deref() {
        None | Some("running") => Job::Running,
        Some(_) => Job::Done,
    })
}

/// Remembers for `ttl_secs` that the job is done.
pub async fn finish_job(key: &str, ttl_secs: u64) -> Result<(), Unavailable> {
    put(key, "1", ttl_secs).await
}

pub async fn delete_token(id: &str) -> Result<bool, Unavailable> {
    let mut c = conn()?;
    let n: i64 = redis::cmd("DEL")
        .arg(format!("{TOKEN_PREFIX}{id}"))
        .query_async(&mut c)
        .await
        .map_err(unavailable)?;
    let _ = redis::cmd("SREM")
        .arg(TOKEN_INDEX)
        .arg(id)
        .query_async::<()>(&mut c)
        .await;
    Ok(n > 0)
}

async fn index_add(c: &mut Conn, id: &str) {
    if let Err(e) = redis::cmd("SADD")
        .arg(TOKEN_INDEX)
        .arg(id)
        .query_async::<()>(c)
        .await
    {
        tracing::warn!(event = "valkey_index_failed", error = %e);
    }
}

/// Calls `f(id, row)` for every indexed token, where `row` is `(kind, plan, limit, until)`.
/// Ids whose token no longer exists are dropped from the index.
pub async fn for_each_token(
    mut f: impl FnMut(String, (String, String, String, String)),
) -> Result<(), Unavailable> {
    let mut c = conn()?;
    let mut cursor: u64 = 0;
    loop {
        let (next, ids): (u64, Vec<String>) = redis::cmd("SSCAN")
            .arg(TOKEN_INDEX)
            .arg(cursor)
            .arg("COUNT")
            .arg(200)
            .query_async(&mut c)
            .await
            .map_err(unavailable)?;
        for id in ids {
            let row: Vec<Option<String>> = redis::cmd("HMGET")
                .arg(format!("{TOKEN_PREFIX}{id}"))
                .arg(&["kind", "plan", "limit", "until"])
                .query_async(&mut c)
                .await
                .map_err(unavailable)?;
            let f_ = |i: usize| row.get(i).cloned().flatten().unwrap_or_default();
            if row.iter().all(Option::is_none) {
                let _ = redis::cmd("SREM")
                    .arg(TOKEN_INDEX)
                    .arg(&id)
                    .query_async::<()>(&mut c)
                    .await;
            } else {
                f(id, (f_(0), f_(1), f_(2), f_(3)));
            }
        }
        if next == 0 {
            return Ok(());
        }
        cursor = next;
    }
}

/// Number of currently valid tokens per (kind, plan); used for the `tokens_active` gauge.
pub async fn count_active_tokens(
) -> Result<std::collections::HashMap<(String, String), u64>, Unavailable> {
    let mut counts = std::collections::HashMap::new();
    let now = now();
    for_each_token(|_, (kind, plan, _, until)| {
        if until.parse::<u64>().is_ok_and(|u| u > now) && !kind.is_empty() {
            let plan = if plan.is_empty() { kind.clone() } else { plan };
            *counts.entry((kind, plan)).or_insert(0u64) += 1;
        }
    })
    .await?;
    Ok(counts)
}

/// Standalone Valkey only: adds tokens created before the index existed (`SCAN` covers a
/// single node, so this is skipped in cluster mode where the index has always been present).
async fn backfill_index(c: &mut Conn) {
    if !matches!(c, Conn::Single(_)) {
        return;
    }
    let mut cursor: u64 = 0;
    loop {
        let Ok((next, keys)): Result<(u64, Vec<String>), _> = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(format!("{TOKEN_PREFIX}*"))
            .arg("COUNT")
            .arg(500)
            .query_async(c)
            .await
        else {
            return;
        };
        for key in keys {
            index_add(c, &key[TOKEN_PREFIX.len()..]).await;
        }
        if next == 0 {
            return;
        }
        cursor = next;
    }
}

/// Atomic token bucket. Returns 0 if allowed, otherwise the seconds to wait.
const BUCKET_SCRIPT: &str = r#"
local capacity = tonumber(ARGV[1])
local per_sec = tonumber(ARGV[2])
local cost = tonumber(ARGV[3])
local t = redis.call('TIME')
local now = tonumber(t[1]) + tonumber(t[2]) / 1000000
local state = redis.call('HMGET', KEYS[1], 'tokens', 'ts')
local tokens = tonumber(state[1])
local ts = tonumber(state[2])
if tokens == nil then tokens = capacity; ts = now end
tokens = math.min(capacity, tokens + math.max(0, now - ts) * per_sec)
local wait = 0
if tokens >= cost then
  tokens = tokens - cost
else
  wait = math.ceil((cost - tokens) / per_sec)
  if wait < 1 then wait = 1 end
end
redis.call('HSET', KEYS[1], 'tokens', tostring(tokens), 'ts', tostring(now))
redis.call('EXPIRE', KEYS[1], 120)
return wait
"#;

/// `Ok(Ok(()))` if allowed, `Ok(Err(wait_secs))` if the limit is reached.
pub async fn take(client: &Client, cost: u32) -> Result<Result<(), u64>, Unavailable> {
    let per_sec = client.limit as f64 / 60.0;
    let wait: i64 = redis::Script::new(BUCKET_SCRIPT)
        .key(match client.kind {
            Kind::Service => format!("pdfcraft:rl:svc:{}", client.id),
            _ => format!("pdfcraft:rl:{}", client.id),
        })
        .arg(client.limit)
        .arg(per_sec)
        .arg(cost)
        .invoke_async(&mut conn()?)
        .await
        .map_err(unavailable)?;
    Ok(if wait == 0 {
        Ok(())
    } else {
        Err(wait.max(1) as u64)
    })
}

fn arg_value(args: &[String], name: &str) -> Option<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

pub(crate) fn die(msg: impl std::fmt::Display, code: i32) -> ! {
    eprintln!("{msg}");
    std::process::exit(code)
}

const USAGE: &str = "usage: pdfcraft-backend tokens <create --plan <name> [--days <n>] | create-free | create-service <id> <--plan <name> | --limit <n>> | list | extend <id> --days <n> | revoke <id>>";

/// `tokens create-service <id> --plan <name> | --limit <n>`: generates a static service token and
/// prints it once together with the `SERVICE_TOKENS` entry (hash only). Needs no Valkey.
fn create_service(args: &[String]) {
    let Some(id) = args.get(2).filter(|a| !a.starts_with("--")) else {
        die(USAGE, 2)
    };
    let Some(limit) = arg_value(args, "--plan").or_else(|| arg_value(args, "--limit")) else {
        die(USAGE, 2)
    };
    let token = format!("ps_{}", random_hex(24));
    let entry = format!("{id}:{}:{limit}", hash_secret(&token));
    let (tokens, problems) = crate::service_tokens::parse(&entry, &config::get().paid_plans);
    if let Some(problem) = problems.first() {
        die(problem, 2)
    }
    let Some(created) = tokens.first() else {
        die(USAGE, 2)
    };
    println!(
        "Created service token `{}` (plan {}, {} invoices/minute, no expiry).",
        created.id, created.plan, created.limit
    );
    println!(
        "Token (shown only once, give it to the caller, the server never stores it):\n{token}"
    );
    println!("Add this line to SERVICE_TOKENS or the file SERVICE_TOKENS_FILE and restart the backend:\n{entry}");
}

/// `tokens ...` subcommands for operators. Returns `true` if a command was handled.
pub async fn run_cli(args: &[String]) -> bool {
    if args.first().map(String::as_str) != Some("tokens") {
        return false;
    }
    let cfg = config::get();
    if args.get(1).map(String::as_str) == Some("create-service") {
        create_service(args);
        return true;
    }
    let Some(url) = &cfg.valkey_url else {
        die("VALKEY_URL must be set", 2)
    };
    let manager = connect(url)
        .await
        .unwrap_or_else(|e| die(format!("cannot connect to Valkey: {e}"), 1));
    let _ = VALKEY.set(manager);
    let days = |default: u64| {
        arg_value(args, "--days")
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(default)
    };
    match args.get(1).map(String::as_str) {
        Some("create") => {
            let Some(plan) = arg_value(args, "--plan").map(|p| p.to_ascii_lowercase()) else {
                die(USAGE, 2)
            };
            let Some(limit) = cfg.plan_limit(&plan) else {
                let names: Vec<_> = cfg.paid_plans.iter().map(|(n, _)| n.as_str()).collect();
                die(
                    format!("unknown plan `{plan}` (PAID_PLANS: {})", names.join(", ")),
                    2,
                )
            };
            let created = create_token(Kind::Paid, &plan, limit, days(30) * 86_400)
                .await
                .unwrap_or_else(|_| die("could not write to Valkey", 1));
            println!("Created paid token `{}` (plan {plan}, {limit} invoices/minute), valid until unix time {}.", created.id, created.valid_until);
            println!(
                "Token (shown only once, store it safely):\n{}",
                created.token
            );
            if !cfg.paid_tokens_enabled {
                println!("Note: PAID_TOKENS_ENABLED is not true, the server rejects paid tokens until you enable it.");
            }
        }
        Some("create-free") => {
            let limit = cfg.free_rate_limit_per_minute;
            let created = create_token(Kind::Free, "free", limit, cfg.free_token_ttl_secs)
                .await
                .unwrap_or_else(|_| die("could not write to Valkey", 1));
            println!(
                "Created free token `{}` ({limit} invoices/minute), valid until unix time {}.\n{}",
                created.id, created.valid_until, created.token
            );
        }
        Some("list") => {
            println!(
                "{:<14} {:<6} {:<12} {:<7} valid until (unix)",
                "id", "kind", "plan", "limit"
            );
            let mut backfill = conn().unwrap_or_else(|_| die("no Valkey", 1));
            backfill_index(&mut backfill).await;
            for_each_token(|id, (kind, plan, limit, until)| {
                println!("{id:<14} {kind:<6} {plan:<12} {limit:<7} {until}")
            })
            .await
            .unwrap_or_else(|_| die("could not read from Valkey", 1));
        }
        Some("extend") => {
            let Some(id) = args.get(2) else { die(USAGE, 2) };
            match extend_paid_token(id, days(30) * 86_400, None).await {
                Ok(Some(until)) => println!("Token {id} is now valid until unix time {until}."),
                Ok(None) => die(format!("no paid token with id {id}"), 1),
                Err(_) => die("could not write to Valkey", 1),
            }
        }
        Some("revoke") => {
            let Some(id) = args.get(2) else { die(USAGE, 2) };
            match delete_token(id).await {
                Ok(true) => println!("Token {id} deleted."),
                Ok(false) => die(format!("no token with id {id}"), 1),
                Err(_) => die("could not write to Valkey", 1),
            }
        }
        _ => die(USAGE, 2),
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_only_well_formed_tokens() {
        assert_eq!(
            parse_token("pf_abc123_deadBEEF"),
            Some((Kind::Free, "abc123", "deadBEEF"))
        );
        assert_eq!(parse_token("pk_01_02"), Some((Kind::Paid, "01", "02")));
        for bad in [
            "",
            "pf",
            "pf_abc",
            "pf__abc",
            "pf_abc_",
            "px_abc_def",
            "pf_xyz_abc",
            "pf_abc_xyz",
            "pf_abc_def_ghi",
            "******",
        ] {
            assert_eq!(parse_token(bad), None, "{bad:?}");
        }
        let long = "a".repeat(65);
        assert_eq!(parse_token(&format!("pf_{long}_aa")), None);
        assert_eq!(parse_token(&format!("pf_aa_{long}")), None);
    }

    #[test]
    fn hashes_are_stable_hex_and_secrets_are_random() {
        assert_eq!(
            hash_secret("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        let a = random_hex(16);
        assert_eq!(a.len(), 32);
        assert!(a.bytes().all(|b| b.is_ascii_hexdigit()));
        assert_ne!(a, random_hex(16));
    }

    #[test]
    fn constant_time_comparison_checks_length_and_content() {
        assert!(ct_eq(b"abc", b"abc"));
        assert!(!ct_eq(b"abc", b"abd"));
        assert!(!ct_eq(b"abc", b"abcd"));
        assert!(!ct_eq(b"", b"a"));
        assert!(ct_eq(b"", b""));
    }

    #[test]
    fn tokens_are_kept_after_their_end_only_when_paid() {
        assert_eq!(expire_at(Kind::Free, 1_000), 1_000);
        assert_eq!(
            expire_at(Kind::Paid, 1_000),
            1_000 + config::get().paid_retention_days * 86_400
        );
    }

    #[test]
    fn reads_cli_options() {
        let args: Vec<String> = ["create", "--plan", "starter", "--days"]
            .map(String::from)
            .to_vec();
        assert_eq!(arg_value(&args, "--plan").as_deref(), Some("starter"));
        assert_eq!(arg_value(&args, "--days"), None);
        assert_eq!(arg_value(&args, "--missing"), None);
    }

    /// Needs a Valkey: `VALKEY_URL=redis://127.0.0.1:6379 cargo test store::tests::valkey`.
    /// Skipped without `VALKEY_URL`. All keys are unique per run, so a shared Valkey is fine.
    #[tokio::test]
    async fn valkey_tokens_markers_and_rate_limit() {
        if std::env::var("VALKEY_URL").is_err() {
            eprintln!("skipped: VALKEY_URL is not set");
            return;
        }
        init().await;
        assert!(is_configured(), "Valkey must be reachable at VALKEY_URL");

        // creating, looking up and rejecting a wrong secret
        let created = create_token(Kind::Paid, "starter", 30, 3_600)
            .await
            .unwrap();
        assert!(created.token.starts_with("pk_"));
        let client = lookup(&created.token).await.unwrap().expect("valid token");
        assert_eq!(client.kind, Kind::Paid);
        assert_eq!(client.plan, "starter");
        assert_eq!(client.limit, 30);
        assert_eq!(client.id, created.id);
        let wrong = format!("pk_{}_{}", created.id, "0".repeat(32));
        assert!(lookup(&wrong).await.unwrap().is_none());
        let as_free = created.token.replacen("pk_", "pf_", 1);
        assert!(lookup(&as_free).await.unwrap().is_none(), "kind must match");
        assert!(lookup("garbage").await.unwrap().is_none());

        // only the hash is stored
        let stored: String = redis::cmd("HGET")
            .arg(format!("{TOKEN_PREFIX}{}", created.id))
            .arg("h")
            .query_async(&mut conn().unwrap())
            .await
            .unwrap();
        assert_eq!(stored.len(), 64);
        assert!(!created.token.contains(&stored));

        // extending moves the end; unknown and free ids are not extended
        let end = token_until(&created.id).await.unwrap().unwrap();
        let extended = extend_paid_token(&created.id, 86_400, None)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(extended, end + 86_400);
        let paid = |id| Payment { id, paid_at: "" };
        // a charge appends its term to the time left, and ends no earlier than its own target
        assert_eq!(
            extend_paid_token_by_charge(&created.id, 4, end, paid("tr_one"))
                .await
                .unwrap(),
            Some(extended + 4)
        );
        let later = extended + 14;
        // the same payment never counts twice (a webhook call that is repeated)
        for _ in 0..2 {
            assert_eq!(
                extend_paid_token_by_charge(&created.id, 4, later, paid("tr_two"))
                    .await
                    .unwrap(),
                Some(later)
            );
        }
        for _ in 0..2 {
            assert_eq!(
                extend_paid_token(&created.id, 5, Some(paid("tr_three")))
                    .await
                    .unwrap(),
                Some(later + 5)
            );
        }
        assert!(has_term(&created.id, "tr_two").await.unwrap());
        assert!(!has_term(&created.id, "tr_other").await.unwrap());
        // withdrawn: the charge takes its grace time with it, the later payment keeps its term
        assert_eq!(
            withdraw_term(&created.id, "tr_two", 0, true).await.unwrap(),
            Some(extended + 4 + 5)
        );
        for _ in 0..2 {
            assert_eq!(
                withdraw_term(&created.id, "tr_one", 0, true).await.unwrap(),
                Some(extended + 5)
            );
        }
        assert_eq!(
            extend_paid_token_by_charge(&created.id, 4, later, paid("tr_two"))
                .await
                .unwrap(),
            Some(extended + 5)
        );
        assert!(paid_token_exists(&created.id).await.unwrap());
        assert_eq!(
            extend_paid_token("ffffffffffff", 5, None).await.unwrap(),
            None
        );
        let free = create_token(Kind::Free, "free", 5, 600).await.unwrap();
        assert!(!paid_token_exists(&free.id).await.unwrap());
        assert_eq!(extend_paid_token(&free.id, 5, None).await.unwrap(), None);

        // expired tokens do not authenticate but stay readable (paid retention)
        let expired = create_token(Kind::Paid, "starter", 30, 0).await.unwrap();
        assert!(lookup(&expired.token).await.unwrap().is_none());
        assert!(paid_token_exists(&expired.id).await.unwrap());

        // receipts: an expired paid token still identifies its holder, other tokens do not
        let retained = lookup_retained(&expired.token).await.unwrap().unwrap();
        assert_eq!(retained.id, expired.id);
        let wrong = format!("pk_{}_{}", expired.id, "0".repeat(32));
        assert!(lookup_retained(&wrong).await.unwrap().is_none());
        assert!(lookup_retained(&free.token).await.unwrap().is_none());
        assert!(add_payment(
            &expired.id,
            Payment {
                id: "tr_old",
                paid_at: "2026-01-01T10:00:00+00:00"
            },
            0
        )
        .await
        .unwrap());
        assert!(add_payment(
            &expired.id,
            Payment {
                id: "tr_new",
                paid_at: "2026-02-01T10:00:00+00:00"
            },
            0
        )
        .await
        .unwrap());
        assert!(!add_payment(&free.id, paid("tr_x"), 0).await.unwrap());
        assert!(!add_payment("ffffffffffff", paid("tr_x"), 0).await.unwrap());
        assert!(!paid_token_exists("ffffffffffff").await.unwrap());
        let listed: Vec<String> = payments(&expired.id)
            .await
            .unwrap()
            .into_iter()
            .map(|(payment, _)| payment)
            .collect();
        assert_eq!(listed, ["tr_new", "tr_old"]);
        assert!(has_payment(&expired.id, "tr_old").await.unwrap());
        assert!(!has_payment(&created.id, "tr_old").await.unwrap());
        // the entries live as long as the token: revoking removes them
        assert!(delete_token(&expired.id).await.unwrap());
        assert!(!has_payment(&expired.id, "tr_old").await.unwrap());

        // the index lists created tokens and revoking removes them
        let mut seen = Vec::new();
        for_each_token(|id, _| seen.push(id)).await.unwrap();
        assert!(seen.contains(&created.id));
        assert!(delete_token(&created.id).await.unwrap());
        assert!(!delete_token(&created.id).await.unwrap());
        assert!(lookup(&created.token).await.unwrap().is_none());
        let active = count_active_tokens().await.unwrap();
        assert!(active.contains_key(&("free".to_string(), "free".to_string())));

        // the set of open withdrawals never loses one with an open record
        let reference = format!("tr_{}", random_hex(8));
        assert!(record_withdrawal(&reference, false).await.unwrap());
        remove_open(&reference).await.unwrap();
        let open = open_withdrawals().await.unwrap();
        assert!(open.iter().any(|w| w.reference == reference));
        set_withdrawal(&reference, "done", "").await.unwrap();
        let open = open_withdrawals().await.unwrap();
        assert!(!open.iter().any(|w| w.reference == reference));

        // one-time markers and values
        let key = format!("pdfcraft:test:{}", random_hex(8));
        assert!(mark_once(&key, 30).await.unwrap());
        assert!(!mark_once(&key, 30).await.unwrap());
        delete_key(&key).await.unwrap();
        assert!(mark_once(&key, 30).await.unwrap());
        delete_key(&key).await.unwrap();
        put(&key, "v", 30).await.unwrap();
        assert_eq!(get_value(&key).await.unwrap().as_deref(), Some("v"));
        assert_eq!(take_value(&key).await.unwrap().as_deref(), Some("v"));
        assert_eq!(take_value(&key).await.unwrap(), None);

        // token bucket: the capacity is used up, then the request has to wait
        let limited = Client {
            id: random_hex(6),
            kind: Kind::Free,
            plan: "free".into(),
            limit: 3,
            created: None,
        };
        for _ in 0..3 {
            assert!(take(&limited, 1).await.unwrap().is_ok());
        }
        let wait = take(&limited, 1).await.unwrap().unwrap_err();
        assert!((1..=60).contains(&wait), "wait {wait}");
        // a cost above the capacity can never be served
        let big = Client {
            id: random_hex(6),
            ..limited.clone()
        };
        assert!(take(&big, 5).await.unwrap().is_err());
        // buckets are per token
        let other = Client {
            id: random_hex(6),
            ..limited.clone()
        };
        assert!(take(&other, 1).await.unwrap().is_ok());
    }
}
