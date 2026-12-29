//! End-to-end tests of the withdrawal function (§ 356a BGB): the backend binary against the Mollie mock
//! (`tools/mock_mollie.py`, needs `python3`) and Valkey. Skipped without `VALKEY_URL`.

use base64::{engine::general_purpose::STANDARD, Engine};
use serde_json::{json, Value};
use std::fs::File;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU16, AtomicU64, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// A name that must appear in the confirmations only.
const NAME: &str = "Zacharias Widerrufer-Testname";
const DAY: i64 = 86_400;

struct Process(Child);

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// A port of its own for every server. They are below the range the system assigns by itself, so no
/// other test or outgoing connection can take the port before the server listens on it.
fn free_port() -> u16 {
    static NEXT: AtomicU16 = AtomicU16::new(20_000);
    loop {
        let port = NEXT.fetch_add(1, Ordering::Relaxed);
        assert!(port < 32_000, "no free port");
        if TcpListener::bind(("127.0.0.1", port)).is_ok() {
            return port;
        }
    }
}

struct Stack {
    api: String,
    mock: String,
    valkey: String,
    log: PathBuf,
    http: reqwest::Client,
    _processes: [Process; 2],
}

/// Starts a mock and a backend that uses it.
async fn start(valkey: &str, mock_env: &[(&str, &str)]) -> Stack {
    let (mock_port, api_port) = (free_port(), free_port());
    // Distinct ids for every run and stack, as the handled payments stay in Valkey
    static STACKS: AtomicU64 = AtomicU64::new(0);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let first_id = millis * 1000 + u128::from(STACKS.fetch_add(1, Ordering::Relaxed)) * 100;
    let mock = Command::new("python3")
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/tools/mock_mollie.py"))
        .arg(mock_port.to_string())
        .env("MOCK_MOLLIE_START", first_id.to_string())
        .envs(mock_env.iter().copied())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("python3 is needed for the Mollie mock");
    let log = std::env::temp_dir().join(format!("pdfcraft-withdrawal-{api_port}.log"));
    let file = File::create(&log).unwrap();
    let api = format!("http://127.0.0.1:{api_port}");
    let backend = backend_command(valkey)
        .env("BIND_ADDR", format!("127.0.0.1:{api_port}"))
        .env("METRICS_ADDR", "off")
        .env("PAID_TOKENS_ENABLED", "true")
        .env("MOLLIE_API_KEY", "test_mock")
        .env("MOLLIE_API_URL", format!("http://127.0.0.1:{mock_port}/v2"))
        .env("PUBLIC_URL", &api)
        .env("MOLLIE_REDIRECT_URL", "http://127.0.0.1/app/")
        .env("PAID_PRICES", "starter:31=2.90")
        .stdout(file.try_clone().unwrap())
        .stderr(file)
        .spawn()
        .unwrap();
    let stack = Stack {
        api,
        mock: format!("http://127.0.0.1:{mock_port}"),
        valkey: valkey.to_string(),
        log,
        http: reqwest::Client::new(),
        _processes: [Process(mock), Process(backend)],
    };
    for url in [format!("{}/health", stack.api), format!("{}/", stack.mock)] {
        let mut ready = false;
        for _ in 0..600 {
            let answer = stack.http.get(&url).send().await;
            if answer.is_ok_and(|a| a.status().is_success()) {
                ready = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(ready, "{url} did not start");
    }
    stack
}

fn backend_command(valkey: &str) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_pdfcraft-backend"));
    command.env("VALKEY_URL", valkey);
    command
}

impl Stack {
    async fn send(&self, request: reqwest::RequestBuilder) -> (u16, Value) {
        let response = request.send().await.unwrap();
        let status = response.status().as_u16();
        (status, response.json().await.unwrap_or_default())
    }

    async fn get(&self, path: &str, token: &str) -> (u16, Value) {
        self.send(
            self.http
                .get(format!("{}{path}", self.api))
                .bearer_auth(token),
        )
        .await
    }

    async fn post(&self, path: &str, token: Option<&str>, body: Value) -> (u16, Value) {
        let mut request = self.http.post(format!("{}{path}", self.api)).json(&body);
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        self.send(request).await
    }

    async fn mock_payment(&self, id: &str) -> Value {
        let url = format!("{}/v2/payments/{id}", self.mock);
        self.send(self.http.get(url).bearer_auth("test_mock"))
            .await
            .1
    }

    async fn mock_page(&self) -> String {
        let response = self.http.get(format!("{}/", self.mock)).send().await;
        response.unwrap().text().await.unwrap()
    }

    /// Checks out and pays at the mock; returns the payment id and the order.
    async fn pay(&self, token_id: Option<&str>, subscription: bool) -> (String, String) {
        let body = json!({ "plan": "starter", "days": 31, "subscription": subscription, "tokenId": token_id });
        let (status, checkout) = self.post("/v1/checkout", None, body).await;
        assert_eq!(status, 200, "{checkout}");
        let url = checkout["checkoutUrl"].as_str().unwrap();
        let payment = url.rsplit('/').next().unwrap().to_string();
        let paid = self
            .send(self.http.post(format!("{}/pay/{payment}", self.mock)))
            .await
            .1;
        assert_eq!(paid["webhook"], 200);
        (payment, checkout["order"].as_str().unwrap().to_string())
    }

    /// The mock's only subscription.
    async fn subscription(&self) -> String {
        let page = self.mock_page().await;
        let id = page.split("<li>sub_").nth(1).unwrap();
        format!("sub_{}", id.split(':').next().unwrap())
    }

    /// A paid charge of the subscription; returns the payment id.
    async fn charge(&self) -> String {
        let url = format!("{}/renew/{}", self.mock, self.subscription().await);
        let (status, charge) = self.send(self.http.post(url)).await;
        assert_eq!((status, &charge["webhook"]), (200, &json!(200)));
        charge["payment"].as_str().unwrap().to_string()
    }

    /// First charge date of the subscription started by the payment.
    async fn subscription_start(&self, payment: &str) -> String {
        let customer = self.mock_payment(payment).await["customerId"].clone();
        let url = format!(
            "{}/v2/customers/{}/subscriptions/{}",
            self.mock,
            customer.as_str().unwrap(),
            self.subscription().await
        );
        let (status, subscription) = self.send(self.http.get(url).bearer_auth("test_mock")).await;
        assert_eq!(status, 200, "{subscription}");
        subscription["startDate"].as_str().unwrap().to_string()
    }

    /// Buys a new token; returns the token and the payment id.
    async fn buy(&self, subscription: bool) -> (String, String) {
        let (payment, order) = self.pay(None, subscription).await;
        let url = format!("{}/v1/tokens/claim?order={order}", self.api);
        let (status, claim) = self.send(self.http.get(url)).await;
        assert_eq!(status, 200, "{claim}");
        (claim["token"].as_str().unwrap().to_string(), payment)
    }

    async fn withdraw(&self, token: &str, payment: &str) -> (u16, Value) {
        let body = json!({ "paymentId": payment, "name": NAME, "lang": "de" });
        self.post("/v1/withdrawals", Some(token), body).await
    }

    async fn manual(&self, reference: &str) -> (u16, Value) {
        let body = json!({ "reference": reference, "name": NAME, "lang": "en" });
        self.post("/v1/withdrawals/manual", None, body).await
    }

    /// Moves all times of the token so that it ends at `until` (stands for time that has passed).
    fn set_token_end(&self, token: &str, until: i64) {
        let mut c = self.connection();
        let key = format!("pdfcraft:token:{}", token_id(token));
        let moved = until - self.token_end(token);
        let fields: Vec<(String, String)> = redis::cmd("HGETALL").arg(&key).query(&mut c).unwrap();
        for (field, value) in fields {
            let is_term = field.starts_with("t:");
            if !(is_term || ["until", "paid", "charged"].contains(&field.as_str())) {
                continue;
            }
            let times: Vec<String> = value
                .split(' ')
                .map(|t| (t.parse::<i64>().unwrap() + moved).to_string())
                .collect();
            redis::cmd("HSET")
                .arg(&key)
                .arg(field)
                .arg(times.join(" "))
                .query::<()>(&mut c)
                .unwrap();
        }
    }

    fn connection(&self) -> redis::Connection {
        let client = redis::Client::open(self.valkey.as_str()).unwrap();
        client.get_connection().unwrap()
    }

    /// State of the payment's webhook call: `running`, `1` (handled) or missing.
    fn set_handled(&self, payment: &str, state: Option<&str>) {
        let key = format!("pdfcraft:mollie:payment:{payment}");
        let command = match state {
            Some(state) => redis::cmd("SET").arg(key).arg(state).to_owned(),
            None => redis::cmd("DEL").arg(key).to_owned(),
        };
        command.query::<()>(&mut self.connection()).unwrap();
    }

    /// Calls the webhook like Mollie does; returns the status.
    async fn webhook(&self, payment: &str) -> u16 {
        let request = self
            .http
            .post(format!("{}/v1/mollie/webhook", self.api))
            .form(&[("id", payment)]);
        self.send(request).await.0
    }

    /// End of the token in seconds since the epoch (from Valkey).
    fn token_end(&self, token: &str) -> i64 {
        let mut c = redis::Client::open(self.valkey.as_str())
            .unwrap()
            .get_connection()
            .unwrap();
        redis::cmd("HGET")
            .arg(format!("pdfcraft:token:{}", token_id(token)))
            .arg("until")
            .query(&mut c)
            .unwrap()
    }

    fn cli(&self, args: &[&str]) -> String {
        let output = backend_command(&self.valkey).args(args).output().unwrap();
        assert!(output.status.success(), "{output:?}");
        String::from_utf8(output.stdout).unwrap()
    }

    /// The name is neither in the log nor in Valkey.
    fn assert_name_not_kept(&self) {
        let log = std::fs::read_to_string(&self.log).unwrap();
        assert!(log.contains("withdrawal_received"), "{log}");
        assert!(!log.contains("Widerrufer"), "name in the log: {log}");
        let mut c = redis::Client::open(self.valkey.as_str())
            .unwrap()
            .get_connection()
            .unwrap();
        let keys: Vec<String> = redis::cmd("KEYS").arg("pdfcraft:*").query(&mut c).unwrap();
        for key in keys {
            let kind: String = redis::cmd("TYPE").arg(&key).query(&mut c).unwrap();
            let command = match kind.as_str() {
                "string" => redis::cmd("GET").arg(&key).to_owned(),
                "hash" => redis::cmd("HGETALL").arg(&key).to_owned(),
                "set" => redis::cmd("SMEMBERS").arg(&key).to_owned(),
                _ => continue,
            };
            let value: redis::Value = command.query(&mut c).unwrap();
            let value = format!("{value:?}");
            assert!(!value.contains("Widerrufer"), "name in {key}: {value}");
        }
    }
}

fn now() -> i64 {
    let since_epoch = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    since_epoch.as_secs() as i64
}

/// `YYYY-MM-DD` (UTC), from Python so that it does not depend on the code under test.
fn utc_date(secs: i64) -> String {
    let code = "import sys, time; print(time.strftime('%Y-%m-%d', time.gmtime(int(sys.argv[1]))))";
    let out = Command::new("python3")
        .args(["-c", code, &secs.to_string()])
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap().trim().to_string()
}

fn token_id(token: &str) -> &str {
    token.split('_').nth(1).unwrap()
}

fn assert_confirmation(answer: &Value, status: &str) {
    assert_eq!(answer["status"], status, "{answer}");
    assert!(answer["declaration"].as_str().unwrap().contains(NAME));
    assert!(answer["receivedAt"].as_str().unwrap().ends_with('Z'));
    let pdf = STANDARD.decode(answer["pdf"].as_str().unwrap()).unwrap();
    assert!(pdf.starts_with(b"%PDF"));
}

fn valkey_url() -> Option<String> {
    let url = std::env::var("VALKEY_URL").ok().filter(|v| !v.is_empty());
    if url.is_none() {
        eprintln!("VALKEY_URL not set, skipping");
    }
    url
}

#[tokio::test]
async fn withdrawals_refund_in_full_and_keep_no_name() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, first) = stack.buy(false).await;
    let first_end = stack.token_end(&token);

    // Renewal of the same token
    let (renewal, _) = stack.pay(Some(token_id(&token)), false).await;
    assert_eq!(stack.token_end(&token), first_end + 31 * DAY);

    let (status, list) = stack.get("/v1/withdrawals", &token).await;
    assert_eq!(status, 200, "{list}");
    let payments = list["payments"].as_array().unwrap();
    assert_eq!(payments.len(), 2, "{list}");
    assert!(payments.iter().all(|p| p["amount"] == "2.90"));
    assert!(payments.iter().all(|p| p["withdrawn"].is_null()));

    // Ids alone never refund or block anything
    let (status, _) = stack.withdraw("", &renewal).await;
    assert_eq!(status, 401);
    let (other, _) = stack.buy(false).await;
    let (status, answer) = stack.withdraw(&other, &renewal).await;
    assert_eq!((status, &answer["error"]), (404, &json!("unknown_payment")));
    for reference in [renewal.clone(), format!("pk_{}_0123", token_id(&token))] {
        let (status, answer) = stack.manual(&reference).await;
        assert_eq!(status, 200, "{answer}");
        assert_confirmation(&answer, "open");
    }
    assert!(stack.mock_payment(&renewal).await["amountRefunded"].is_null());
    assert_eq!(stack.token_end(&token), first_end + 31 * DAY);
    let open = stack.cli(&["withdrawals", "list"]);
    let token_reference = format!("pk_{}", token_id(&token));
    assert!(
        open.contains(&renewal) && open.contains(&token_reference),
        "{open}"
    );
    assert!(!open.contains("_0123"), "secret stored: {open}");
    stack.cli(&["withdrawals", "done", &token_reference]);

    // The renewal only: full amount once, also when sent twice at the same time
    let (a, b) = tokio::join!(
        stack.withdraw(&token, &renewal),
        stack.withdraw(&token, &renewal)
    );
    assert_eq!((a.0, b.0), (200, 200), "{} {}", a.1, b.1);
    let refunded = if a.1["status"] == "refunded" {
        a.1
    } else {
        b.1
    };
    assert_confirmation(&refunded, "refunded");
    assert_eq!(
        stack.mock_payment(&renewal).await["amountRefunded"]["value"],
        "2.90"
    );
    assert_eq!(stack.token_end(&token), first_end);
    assert!(!stack.cli(&["withdrawals", "list"]).contains(&renewal));
    // Repeating it confirms again without another refund or shortening
    let (status, again) = stack.withdraw(&token, &renewal).await;
    assert_eq!(status, 200);
    assert_confirmation(&again, "refunded");
    // The webhook that follows a refund does not add the time again
    assert_eq!(stack.webhook(&renewal).await, 200);
    assert_eq!(stack.token_end(&token), first_end);
    assert_eq!(stack.get("/v1/token", &token).await.0, 200);

    // Without paid time left the token is blocked, but the confirmation can still be repeated
    let (status, answer) = stack.withdraw(&token, &first).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    assert_eq!(stack.get("/v1/token", &token).await.0, 401);
    let (_, list) = stack.get("/v1/withdrawals", &token).await;
    let payments = list["payments"].as_array().unwrap();
    assert!(
        payments.iter().all(|p| p["withdrawn"] == "refunded"),
        "{list}"
    );
    stack.assert_name_not_kept();
}

#[tokio::test]
async fn withdrawal_of_a_subscription_ends_it_and_the_period_is_limited() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, payment) = stack.buy(true).await;
    assert!(stack.mock_page().await.contains(": active"));

    // A payment from long ago is neither listed nor refunded
    let mut c = redis::Client::open(valkey.as_str())
        .unwrap()
        .get_connection()
        .unwrap();
    let key = format!("pdfcraft:token:{}", token_id(&token));
    let field = format!("r:{payment}");
    let paid_at: String = redis::cmd("HGET")
        .arg(&key)
        .arg(&field)
        .query(&mut c)
        .unwrap();
    let set = |value: &str, c: &mut redis::Connection| {
        redis::cmd("HSET")
            .arg(&key)
            .arg(&field)
            .arg(value)
            .query::<()>(c)
            .unwrap()
    };
    set("2026-01-05T10:00:00+00:00", &mut c);
    let (_, list) = stack.get("/v1/withdrawals", &token).await;
    assert_eq!(list["payments"], json!([]));
    let (status, answer) = stack.withdraw(&token, &payment).await;
    assert_eq!(
        (status, &answer["error"]),
        (409, &json!("withdrawal_period_over"))
    );
    assert!(stack.mock_payment(&payment).await["amountRefunded"].is_null());
    set(&paid_at, &mut c);

    let (status, answer) = stack.withdraw(&token, &payment).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    let page = stack.mock_page().await;
    assert!(
        page.contains(": canceled") && !page.contains(": active"),
        "{page}"
    );
    assert_eq!(stack.get("/v1/token", &token).await.0, 401);

    let (status, answer) = stack.manual("pk_not-a-token").await;
    assert_eq!(
        (status, &answer["error"]),
        (400, &json!("invalid_reference"))
    );
    stack.assert_name_not_kept();
}

#[tokio::test]
async fn a_failed_refund_stays_open_for_the_operator() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[("MOCK_MOLLIE_FAIL_REFUNDS", "1")]).await;
    let (token, payment) = stack.buy(false).await;

    let (status, answer) = stack.withdraw(&token, &payment).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "open");
    // The contract has ended anyway
    assert_eq!(stack.get("/v1/token", &token).await.0, 401);
    let open = stack.cli(&["withdrawals", "list"]);
    let line = open.lines().find(|l| l.starts_with(&payment)).unwrap();
    assert!(line.ends_with("refund"), "{line}");

    stack.cli(&["withdrawals", "done", &payment]);
    assert!(!stack.cli(&["withdrawals", "list"]).contains(&payment));
    let (status, answer) = stack.withdraw(&token, &payment).await;
    assert_eq!(status, 200);
    assert_confirmation(&answer, "refunded");
    stack.assert_name_not_kept();
}

#[tokio::test]
async fn a_subscription_never_costs_paid_time() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, first) = stack.buy(false).await;
    // Renewed as a subscription while there is still time left: the first charge waits for its end
    let (renewal, _) = stack.pay(Some(token_id(&token)), true).await;
    let paid_until = stack.token_end(&token);
    assert!(paid_until > now() + 61 * DAY);
    assert_eq!(
        stack.subscription_start(&renewal).await,
        utc_date(paid_until)
    );

    // A charge that comes early (20 days left) adds its full 31 days
    let before = now() + 20 * DAY;
    stack.set_token_end(&token, before);
    let charge = stack.charge().await;
    assert!(![&first, &renewal].contains(&&charge));
    assert_eq!(stack.token_end(&token), before + 31 * DAY);

    // Its withdrawal takes exactly that away again
    let (status, answer) = stack.withdraw(&token, &charge).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    assert_eq!(stack.token_end(&token), before);
    assert_eq!(stack.get("/v1/token", &token).await.0, 200);
    stack.assert_name_not_kept();
}

#[tokio::test]
async fn grace_days_of_a_subscription_do_not_add_up() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, payment) = stack.buy(true).await;
    assert_eq!(
        stack.subscription_start(&payment).await,
        utc_date(stack.token_end(&token))
    );

    // On the day the paid time ends, then with the three grace days left: always 31 + 3 days
    for left in [0, 3 * DAY] {
        stack.set_token_end(&token, now() + left);
        stack.charge().await;
        let ends_in = stack.token_end(&token) - now();
        assert!((ends_in - 34 * DAY).abs() < 60, "{left}: {ends_in}");
    }
}

#[tokio::test]
async fn a_client_that_goes_away_does_not_stop_the_refund() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[("MOCK_MOLLIE_REFUND_DELAY", "2")]).await;
    let (token, payment) = stack.buy(false).await;
    let body = json!({ "paymentId": payment, "name": NAME, "lang": "de" });
    let aborted = stack
        .http
        .post(format!("{}/v1/withdrawals", stack.api))
        .bearer_auth(&token)
        .timeout(Duration::from_millis(500))
        .json(&body)
        .send()
        .await;
    assert!(aborted.is_err());

    let mut refunded = false;
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        refunded = !stack.mock_payment(&payment).await["amountRefunded"].is_null()
            && !stack.cli(&["withdrawals", "list"]).contains(&payment);
        if refunded {
            break;
        }
    }
    assert!(refunded, "the refund was not finished");
}

#[tokio::test]
async fn withdrawing_a_renewal_keeps_what_a_later_charge_paid_for() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, _) = stack.buy(true).await;
    let (renewal, _) = stack.pay(Some(token_id(&token)), false).await;

    // The first charge comes while the renewal's 31 days are still left
    stack.set_token_end(&token, now() + 31 * DAY);
    let charge = stack.charge().await;
    let charged_to = stack.token_end(&token);
    assert!((charged_to - now() - 62 * DAY).abs() < 60);

    // Without the renewal the charge still pays for 31 days from now plus the grace days
    let (status, answer) = stack.withdraw(&token, &renewal).await;
    assert_eq!(status, 200, "{answer}");
    let left = stack.token_end(&token) - now();
    assert!((left - 34 * DAY).abs() < 60, "{left}");
    // Withdrawing the charge as well leaves nothing
    let (status, answer) = stack.withdraw(&token, &charge).await;
    assert_eq!(status, 200, "{answer}");
    assert!(stack.token_end(&token) <= now());
    assert_eq!(stack.get("/v1/token", &token).await.0, 401);
}

#[tokio::test]
async fn a_repeated_webhook_call_never_adds_time_twice() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, first) = stack.buy(false).await;
    let (renewal, _) = stack.pay(Some(token_id(&token)), true).await;
    let charge = stack.charge().await;
    let end = stack.token_end(&token);
    let tokens = || {
        let count: usize = redis::cmd("SCARD")
            .arg("pdfcraft:tokens")
            .query(&mut stack.connection())
            .unwrap();
        count
    };
    let subscriptions = stack.mock_page().await.matches("<li>sub_").count();
    assert_eq!(subscriptions, 1);
    for payment in [&first, &renewal, &charge] {
        // Another call is still at it: Mollie has to come back
        stack.set_handled(payment, Some("running"));
        assert_eq!(stack.webhook(payment).await, 503);
        // That call was interrupted after its work, before the payment was marked as handled
        stack.set_handled(payment, None);
        let before = tokens();
        assert_eq!(stack.webhook(payment).await, 200);
        assert_eq!(stack.token_end(&token), end);
        // Other tests may add tokens at the same time, but this payment's token is not made again
        assert!(tokens() >= before);
        let (_, list) = stack.get("/v1/withdrawals", &token).await;
        assert_eq!(list["payments"].as_array().unwrap().len(), 3, "{list}");
    }
    assert_eq!(stack.mock_page().await.matches("<li>sub_").count(), 1);
}

#[tokio::test]
async fn a_webhook_call_that_is_cut_off_still_counts() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[("MOCK_MOLLIE_SUBSCRIPTION_DELAY", "1")]).await;
    let (token, _) = stack.buy(true).await;
    let end = stack.token_end(&token);
    let subscription = stack.subscription().await;
    let url = format!("{}/renew/{subscription}?timeout=0.3", stack.mock);
    let (_, charge) = stack.send(stack.http.post(url)).await;
    assert_eq!(charge["webhook"], 0, "{charge}");
    let mut extended = false;
    for _ in 0..100 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        extended = stack.token_end(&token) == end + 31 * DAY;
        if extended {
            break;
        }
    }
    assert!(extended, "the charge was lost");
}

#[tokio::test]
async fn withdrawing_a_charge_keeps_paid_days_but_not_grace_days() {
    let Some(valkey) = valkey_url() else { return };
    // Two paid days left when the charge comes: they stay
    let stack = start(&valkey, &[]).await;
    let (token, _) = stack.buy(true).await;
    let end = now() + 2 * DAY;
    stack.set_token_end(&token, end);
    let charge = stack.charge().await;
    let (status, answer) = stack.withdraw(&token, &charge).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    assert_eq!(stack.token_end(&token), end);
    assert_eq!(stack.get("/v1/token", &token).await.0, 200);

    // Two of the three grace days of the previous charge left: nothing paid remains
    let stack = start(&valkey, &[]).await;
    let (token, _) = stack.buy(true).await;
    stack.set_token_end(&token, now());
    stack.charge().await;
    stack.set_token_end(&token, now() + 2 * DAY);
    let charge = stack.charge().await;
    let (status, answer) = stack.withdraw(&token, &charge).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    assert_eq!(stack.get("/v1/token", &token).await.0, 401);
}

#[tokio::test]
async fn withdrawing_an_earlier_payment_moves_the_subscription_start() {
    let Some(valkey) = valkey_url() else { return };
    let stack = start(&valkey, &[]).await;
    let (token, first) = stack.buy(false).await;
    let (renewal, _) = stack.pay(Some(token_id(&token)), true).await;
    let (status, answer) = stack.withdraw(&token, &first).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    let end = stack.token_end(&token);
    assert!((end - now() - 31 * DAY).abs() < 60, "{end}");
    assert_eq!(stack.subscription_start(&renewal).await, utc_date(end));
    assert!(stack.mock_page().await.contains(": active"));

    // Refused by Mollie: refunded, but the start stays on the operator's list
    let stack = start(&valkey, &[("MOCK_MOLLIE_FAIL_SUBSCRIPTION_UPDATES", "1")]).await;
    let (token, first) = stack.buy(false).await;
    stack.pay(Some(token_id(&token)), true).await;
    let (status, answer) = stack.withdraw(&token, &first).await;
    assert_eq!(status, 200, "{answer}");
    assert_confirmation(&answer, "refunded");
    let open = stack.cli(&["withdrawals", "list"]);
    let line = open.lines().find(|l| l.starts_with(&first)).unwrap();
    assert!(line.ends_with("subscription"), "{line}");
}
