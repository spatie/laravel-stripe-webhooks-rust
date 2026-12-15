//! Stripe behavior through the real webhook client, Laravel runtime and SQLite.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use async_trait::async_trait;
use hmac::{Hmac, KeyInit, Mac};
use laravel::{
    Application, db,
    foundation::ApplicationBuilder,
    http::{Request, Response},
};
use serde_json::{Value, json};
use sha2::Sha256;
use spatie_laravel_stripe_webhooks::{
    Config, ProcessStripeWebhookJob, StripeWebhookCall, StripeWebhookEvent, service_provider,
    webhook_client::*,
};

fn configure() -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env(
            "DATABASE_URL",
            "sqlite:////laravel-testing/memory?mode=memory&cache=private",
        )
        .refresh_database()
        .with_providers(|providers| {
            providers.add(spatie_laravel_stripe_webhooks::webhook_client::service_provider());
            providers.add(service_provider());
        })
        .with_config(|config, _| {
            config.set(Config::new("whsec_route"));
        })
        .with_routing(|routing, _| {
            routing.routes(|route| {
                route.post("/stripe", spatie_laravel_stripe_webhooks::stripe_webhooks);
            });
        })
}

fn app() -> Application {
    configure().create()
}

#[laravel::test(app = app)]
async fn http_signature_tolerance_uses_the_application_clock_and_original_bytes(app: Application) {
    use laravel::testing::MakesHttpRequests;

    let events = laravel::event::fake().only::<StripeWebhookEvent>();
    let body = r#"{"id":"evt_frozen", "type":"invoice.paid"}"#;
    // Generated independently with Python's hmac over the literal body above.
    let signature =
        "t=1700000000,v1=7369cc751e1f66baaec414900c8bedd8e28f134d44fa2c224349c18dc27a652c";
    for (time, status) in [
        ("2023-11-14T22:08:19Z", 400),
        ("2023-11-14T22:08:20Z", 200),
        ("2023-11-14T22:18:20Z", 200),
        ("2023-11-14T22:18:21Z", 400),
    ] {
        app.travel_to(time.parse::<laravel::time::Timestamp>().unwrap());
        app.post("/stripe")
            .header("Stripe-Signature", signature)
            .header("content-type", "application/json")
            .body(body)
            .await
            .assert_status(status);
    }
    app.travel_to(
        "2023-11-14T22:13:20Z"
            .parse::<laravel::time::Timestamp>()
            .unwrap(),
    );
    app.post("/stripe")
        .header("Stripe-Signature", signature)
        .header("content-type", "application/json")
        .body(r#"{"id":"evt_frozen","type":"invoice.paid"}"#)
        .await
        .assert_status(400);
    assert_eq!(db::table("webhook_calls").count().await.unwrap(), 1);
    events.assert_dispatched_times::<StripeWebhookEvent>(1);
}

fn request(payload: &Value, secret: &str, query: &str) -> Request {
    let body = payload.to_string();
    let now = laravel::now().timestamp().as_second();
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{now}.{body}").as_bytes());
    let signature = format!("t={now},v1={}", hex::encode(mac.finalize().into_bytes()));
    Request::from_http(
        http::Request::builder()
            .method("POST")
            .uri(format!("https://example.com/stripe{query}"))
            .header("content-type", "application/json")
            .header("Stripe-Signature", signature)
            .body(axum::body::Body::from(body))
            .unwrap(),
    )
}

#[derive(Clone, Default)]
struct Collect(Arc<Mutex<Vec<WebhookCall>>>);

#[async_trait]
impl ProcessWebhookJob<WebhookCall> for Collect {
    async fn dispatch(&self, call: WebhookCall) -> Result<(), Error> {
        self.0.lock().unwrap().push(call);
        Ok(())
    }
}

#[tokio::test]
async fn route_loads_configuration_and_verifies_a_real_http_request() {
    use laravel::testing::MakesHttpRequests;
    let app = app();
    let payload = json!({"id":"evt_http", "type":"invoice.paid"});
    let signed = app
        .scope(async || request(&payload, "whsec_route", ""))
        .await;
    app.post("/stripe")
        .header(
            "Stripe-Signature",
            signed.header("Stripe-Signature").unwrap(),
        )
        .json(&payload)
        .await
        .assert_ok();
    app.post("/stripe")
        .header("Stripe-Signature", "invalid")
        .json(&payload)
        .await
        .assert_status(400);
    app.scope(async || {
        assert_eq!(
            db::table("webhook_calls")
                .first::<WebhookCall>()
                .await
                .unwrap()
                .unwrap()
                .payload,
            payload
        );
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 1);
    })
    .await;
}

#[tokio::test]
async fn stored_body_ids_filter_duplicates_without_query_or_other_provider_interference() {
    let app = app();
    app.scope(async || {
        let events = laravel::event::fake().only::<StripeWebhookEvent>();
        let jobs = Collect::default();
        let mut config = Config::new("whsec_test");
        config.jobs = ProcessStripeWebhookJob::default().job("invoice_paid", jobs.clone());
        let processor = config.processor();
        let payload = json!({"id":"evt_one", "type":"invoice.paid"});
        let foreign = WebhookConfig::new("another-provider", "irrelevant");
        let mut foreign_request = request(&payload, "whsec_test", "");
        foreign_request.load_input().await.unwrap();
        DatabaseWebhookCallModel
            .store_webhook(&foreign, &foreign_request, &[])
            .await
            .unwrap();
        assert_eq!(
            processor
                .process(request(&payload, "whsec_test", ""))
                .await
                .unwrap()
                .into_http()
                .status(),
            200
        );
        let _ = processor
            .process(request(&payload, "whsec_test", "?id=evt_other"))
            .await
            .unwrap();
        let _ = processor
            .process(request(
                &json!({"id":"evt_one", "type":"another.type"}),
                "whsec_test",
                "",
            ))
            .await
            .unwrap();
        let _ = processor
            .process(request(
                &json!({"id":"evt_two", "type":"invoice.paid"}),
                "whsec_test",
                "?id=evt_one",
            ))
            .await
            .unwrap();
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 3);
        let calls = jobs.0.lock().unwrap();
        assert_eq!(
            calls
                .iter()
                .map(|call| call.payload["id"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["evt_one", "evt_two"]
        );
        let dispatched = events.dispatched::<StripeWebhookEvent>();
        assert_eq!(dispatched.len(), 2);
        assert_eq!(dispatched[0].name(), "stripe-webhooks::invoice.paid");
        assert_eq!(dispatched[0].webhook_call.id, calls[0].id);
    })
    .await;
}

#[tokio::test]
async fn invalid_signatures_are_not_stored_and_missing_types_are_recorded_as_failures() {
    let app = app();
    app.scope(async || {
        let events = laravel::event::fake().only::<StripeWebhookEvent>();
        let processor = Config::new("whsec_test").processor();
        assert!(matches!(
            processor
                .process(request(
                    &json!({"id":"evt_bad", "type":"invoice.paid"}),
                    "wrong",
                    ""
                ))
                .await,
            Err(Error::InvalidWebhookSignature)
        ));
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 0);
        for (index, value) in [Value::Null, json!(""), json!(12)].into_iter().enumerate() {
            assert!(
                processor
                    .process(request(
                        &json!({"id":format!("evt_{index}"), "type":value}),
                        "whsec_test",
                        ""
                    ))
                    .await
                    .is_err()
            );
        }
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 3);
        let call = db::table("webhook_calls")
            .order_by(db::col("id").asc())
            .first::<WebhookCall>()
            .await
            .unwrap()
            .unwrap();
        assert!(
            call.exception.unwrap()["message"]
                .as_str()
                .unwrap()
                .contains("event type")
        );
        assert!(events.dispatched::<StripeWebhookEvent>().is_empty());
    })
    .await;
}

#[derive(laravel::queue::Queueable)]
struct InvoiceJob {
    call: WebhookCall,
}

#[laravel::queue::job]
impl InvoiceJob {
    async fn handle(self) {}
}

#[derive(laravel::queue::Queueable)]
struct DefaultJob {
    call: WebhookCall,
}

#[laravel::queue::job]
impl DefaultJob {
    async fn handle(self) {}
}

#[tokio::test]
async fn dispatches_typed_native_jobs_with_fallback_and_events_even_without_jobs() {
    let app = app();
    app.scope(async || {
        let queue = laravel::queue::fake();
        let events = laravel::event::fake().only::<StripeWebhookEvent>();
        let mut config = Config::new("whsec_test");
        config.jobs = ProcessStripeWebhookJob::default()
            .job(
                "invoice.paid",
                QueuedJob::new(|call| InvoiceJob { call })
                    .on_connection("sync")
                    .on_queue("payments"),
            )
            .default_job(QueuedJob::new(|call| DefaultJob { call }));
        let _ = config
            .processor()
            .process(request(
                &json!({"id":"evt_paid", "type":"invoice.paid"}),
                "whsec_test",
                "",
            ))
            .await
            .unwrap();
        let _ = config
            .processor()
            .process(request(
                &json!({"id":"evt_default", "type":"charge.refunded"}),
                "whsec_test",
                "",
            ))
            .await
            .unwrap();
        let _ = Config::new("whsec_test")
            .processor()
            .process(request(
                &json!({"id":"evt_only_event", "type":"customer.created"}),
                "whsec_test",
                "",
            ))
            .await
            .unwrap();
        let jobs = queue.pushed::<InvoiceJob>();
        assert_eq!(jobs.len(), 1);
        assert_eq!(jobs[0].connection(), "sync");
        assert_eq!(jobs[0].queue(), "payments");
        assert_eq!(jobs[0].job().call.payload["id"], "evt_paid");
        let fallback = queue.pushed::<DefaultJob>();
        assert_eq!(fallback.len(), 1);
        assert_eq!(fallback[0].job().call.payload["id"], "evt_default");
        assert_eq!(events.dispatched::<StripeWebhookEvent>().len(), 3);
    })
    .await;
}

#[tokio::test]
async fn connect_uses_the_selected_secret_and_retains_the_connected_account() {
    let app = app();
    app.scope(async || {
        let jobs = Collect::default();
        let mut config = Config::new("whsec_default");
        config
            .signing_secrets
            .insert("connect".into(), "whsec_connect".into());
        config.jobs = ProcessStripeWebhookJob::default().default_job(jobs.clone());
        let payload = json!({"id":"evt_connect", "type":"invoice.paid", "account":"acct_17"});
        let processor = config.processor_for("connect").unwrap();
        assert!(
            processor
                .process(request(&payload, "whsec_default", ""))
                .await
                .is_err()
        );
        assert!(config.processor_for("unknown").is_err());
        let _ = processor
            .process(request(&payload, "whsec_connect", ""))
            .await
            .unwrap();
        assert_eq!(jobs.0.lock().unwrap()[0].payload["account"], "acct_17");
        let debug = format!("{config:?}");
        assert!(!debug.contains("whsec_default") && !debug.contains("whsec_connect"));
    })
    .await;
}

struct FailOnce(AtomicBool);
#[async_trait]
impl ProcessWebhookJob<WebhookCall> for FailOnce {
    async fn dispatch(&self, _: WebhookCall) -> Result<(), Error> {
        if !self.0.swap(true, Ordering::SeqCst) {
            return Err(Error::Custom("temporary failure".into()));
        }
        Ok(())
    }
}

#[tokio::test]
async fn retrying_stored_calls_clears_the_previous_processing_exception() {
    let app = app();
    app.scope(async || {
        let mut config = Config::new("whsec_test");
        config.jobs =
            ProcessStripeWebhookJob::default().default_job(FailOnce(AtomicBool::new(false)));
        let processor = config.processor();
        assert!(
            processor
                .process(request(
                    &json!({"id":"evt_retry", "type":"invoice.paid"}),
                    "whsec_test",
                    ""
                ))
                .await
                .is_err()
        );
        let mut call = db::table("webhook_calls")
            .first::<WebhookCall>()
            .await
            .unwrap()
            .unwrap();
        assert_eq!(
            call.exception.as_ref().unwrap()["message"],
            "temporary failure"
        );
        processor.dispatch(&mut call).await.unwrap();
        assert!(
            WebhookCall::find(call.id)
                .await
                .unwrap()
                .unwrap()
                .exception
                .is_none()
        );
        assert_eq!(db::table("webhook_calls").count().await.unwrap(), 1);
    })
    .await;
}

#[derive(Clone)]
struct CustomCall {
    payload: Value,
    tenant: u32,
}
impl StripeWebhookCall for CustomCall {
    fn stripe_payload(&self) -> &Value {
        &self.payload
    }
}
struct CustomModel;
#[async_trait]
impl WebhookCallLookup for CustomModel {
    async fn exists(&self, _: &str, _: &str, _: &str) -> Result<bool, Error> {
        Ok(false)
    }
}
#[async_trait]
impl WebhookCallModel for CustomModel {
    type Call = CustomCall;
    async fn store_webhook(
        &self,
        _: &WebhookConfig,
        request: &Request,
        _: &[Attachment],
    ) -> Result<CustomCall, Error> {
        Ok(CustomCall {
            payload: request.parse()?,
            tenant: 17,
        })
    }
    async fn save_exception(&self, _: &mut CustomCall, _: Option<Value>) -> Result<(), Error> {
        Ok(())
    }
}
struct CustomSignature;
impl SignatureValidator for CustomSignature {
    fn is_valid(&self, request: &Request, _: &WebhookConfig) -> Result<bool, Error> {
        Ok(request.header("Stripe-Signature").is_some())
    }
}
struct CustomProfile;
#[async_trait]
impl WebhookProfile for CustomProfile {
    async fn should_process(
        &self,
        request: &Request,
        _: &dyn WebhookCallLookup,
    ) -> Result<bool, Error> {
        Ok(request.parse::<Value>()?["accept"] == true)
    }
}
struct CustomResponse;
impl RespondsToWebhook for CustomResponse {
    fn respond_to_valid_webhook(&self, _: &Request, _: &WebhookConfig) -> Result<Response, Error> {
        Ok(Response::new("custom").with_status(202))
    }
}
#[derive(Clone, Default)]
struct CustomJob(Arc<Mutex<Vec<u32>>>);
#[async_trait]
impl ProcessWebhookJob<CustomCall> for CustomJob {
    async fn dispatch(&self, call: CustomCall) -> Result<(), Error> {
        self.0.lock().unwrap().push(call.tenant);
        Ok(())
    }
}

#[tokio::test]
async fn signature_profile_response_model_and_per_event_jobs_are_all_swappable() {
    let app = app();
    app.scope(async || {
        let jobs = CustomJob::default();
        let mut config = Config::new("unused");
        config.webhook.signature_validator = Arc::new(CustomSignature);
        config.webhook.webhook_profile = Arc::new(CustomProfile);
        config.webhook.webhook_response = Arc::new(CustomResponse);
        let processor = WebhookProcessor::new(
            config.webhook_config(None).unwrap(),
            CustomModel,
            ProcessStripeWebhookJob::default().job("invoice.paid", jobs.clone()),
        );
        for accept in [false, true] {
            let response = processor
                .process(request(
                    &json!({"type":"invoice.paid", "accept":accept}),
                    "ignored",
                    "",
                ))
                .await
                .unwrap();
            assert_eq!(response.into_http().status(), 202);
        }
        assert_eq!(*jobs.0.lock().unwrap(), [17]);
    })
    .await;
}

struct CustomTableModel;

#[async_trait]
impl WebhookCallLookup for CustomTableModel {
    async fn exists(&self, name: &str, payload_key: &str, value: &str) -> Result<bool, Error> {
        Ok(db::table("custom_webhook_calls")
            .filter(db::col("name").eq(name))
            .filter(db::col(format!("payload->{payload_key}")).eq(value))
            .exists()
            .await?)
    }
}

#[async_trait]
impl WebhookCallModel for CustomTableModel {
    type Call = CustomCall;

    async fn store_webhook(
        &self,
        config: &WebhookConfig,
        request: &Request,
        _: &[Attachment],
    ) -> Result<CustomCall, Error> {
        let payload: Value = request.parse()?;
        db::table("custom_webhook_calls")
            .insert(db::values! { name: config.name.clone(), payload: db::Json(&payload) })
            .await?;
        Ok(CustomCall {
            payload,
            tenant: 17,
        })
    }

    async fn save_exception(&self, _: &mut CustomCall, _: Option<Value>) -> Result<(), Error> {
        Ok(())
    }
}

#[laravel::test(app = app)]
async fn custom_table_duplicates_are_stored_and_dispatched_only_once(_: Application) {
    db::default_connection()
        .unwrap()
        .schema()
        .create("custom_webhook_calls", |table| {
            table.id();
            table.string("name");
            table.json("payload");
        })
        .await
        .unwrap();
    let events = laravel::event::fake().only::<StripeWebhookEvent<CustomCall>>();
    let jobs = CustomJob::default();
    let config = Config::new("whsec_custom");
    let processor = WebhookProcessor::new(
        config.webhook_config(None).unwrap(),
        CustomTableModel,
        ProcessStripeWebhookJob::default().job("invoice.paid", jobs.clone()),
    );
    let payload = json!({"id":"evt_custom_one", "type":"invoice.paid"});
    let mut foreign = request(&payload, "whsec_custom", "");
    foreign.load_input().await.unwrap();
    CustomTableModel
        .store_webhook(
            &WebhookConfig::new("other-provider", "unused"),
            &foreign,
            &[],
        )
        .await
        .unwrap();

    for _ in 0..2 {
        let response = processor
            .process(request(&payload, "whsec_custom", "?id=evt_wrong"))
            .await
            .unwrap();
        assert_eq!(response.into_http().status(), 200);
    }
    assert_eq!(
        db::table("custom_webhook_calls")
            .filter(db::col("name").eq("stripe"))
            .count()
            .await
            .unwrap(),
        1,
    );
    events.assert_dispatched_times::<StripeWebhookEvent<CustomCall>>(1);
    assert_eq!(*jobs.0.lock().unwrap(), [17]);

    let mut default_call = request(
        &json!({"id":"evt_custom_two", "type":"invoice.paid"}),
        "whsec_custom",
        "",
    );
    default_call.load_input().await.unwrap();
    DatabaseWebhookCallModel
        .store_webhook(&config.webhook, &default_call, &[])
        .await
        .unwrap();
    let response = processor
        .process(request(
            &json!({"id":"evt_custom_two", "type":"invoice.paid"}),
            "whsec_custom",
            "?id=evt_custom_one",
        ))
        .await
        .unwrap();
    assert_eq!(response.into_http().status(), 200);
    assert_eq!(db::table("custom_webhook_calls").count().await.unwrap(), 3);
    assert_eq!(db::table("webhook_calls").count().await.unwrap(), 1);
    let dispatched = events.dispatched::<StripeWebhookEvent<CustomCall>>();
    assert_eq!(
        dispatched
            .iter()
            .map(|event| event.webhook_call.payload["id"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["evt_custom_one", "evt_custom_two"],
    );
    assert_eq!(*jobs.0.lock().unwrap(), [17, 17]);
}
