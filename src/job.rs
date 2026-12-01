use std::{collections::BTreeMap, fmt, sync::Arc};

use async_trait::async_trait;
use serde_json::Value;
use spatie_laravel_webhook_client::{Error, ProcessWebhookJob, WebhookCall};

/// Payload access required when using a custom webhook model with Stripe dispatch.
pub trait StripeWebhookCall: Clone + Send + Sync + 'static {
    /// The complete stored Stripe event.
    fn stripe_payload(&self) -> &Value;
}

impl StripeWebhookCall for WebhookCall {
    fn stripe_payload(&self) -> &Value {
        &self.payload
    }
}

/// A validated stored Stripe event, dispatched through Laravel's event system.
#[derive(Clone, Debug)]
pub struct StripeWebhookEvent<C = WebhookCall> {
    /// Original event name, for example `invoice.paid`.
    pub event_type: String,
    /// Application-selected stored call, including Connect's account field.
    pub webhook_call: C,
}

impl<C> StripeWebhookEvent<C> {
    /// Recognizable event name for logging and routing listeners.
    pub fn name(&self) -> String {
        format!("stripe-webhooks::{}", self.event_type)
    }
}

/// Emit Stripe events and dispatch the matching application-owned job.
pub struct ProcessStripeWebhookJob<C = WebhookCall> {
    jobs: BTreeMap<String, Arc<dyn ProcessWebhookJob<C>>>,
    default_job: Option<Arc<dyn ProcessWebhookJob<C>>>,
}

impl<C> Default for ProcessStripeWebhookJob<C> {
    fn default() -> Self {
        Self {
            jobs: BTreeMap::new(),
            default_job: None,
        }
    }
}

impl<C> Clone for ProcessStripeWebhookJob<C> {
    fn clone(&self) -> Self {
        Self {
            jobs: self.jobs.clone(),
            default_job: self.default_job.clone(),
        }
    }
}

impl<C> fmt::Debug for ProcessStripeWebhookJob<C> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProcessStripeWebhookJob")
            .field("event_types", &self.jobs.keys().collect::<Vec<_>>())
            .field("has_default_job", &self.default_job.is_some())
            .finish()
    }
}

impl<C> ProcessStripeWebhookJob<C> {
    /// Map a Stripe event type to an application dispatcher, such as `QueuedJob`.
    /// Dotted names and underscore configuration keys are both accepted.
    #[must_use]
    pub fn job(
        mut self,
        event_type: impl AsRef<str>,
        job: impl ProcessWebhookJob<C> + 'static,
    ) -> Self {
        self.jobs
            .insert(event_type.as_ref().replace('.', "_"), Arc::new(job));
        self
    }

    /// Dispatch this job for event types without an explicit mapping.
    #[must_use]
    pub fn default_job(mut self, job: impl ProcessWebhookJob<C> + 'static) -> Self {
        self.default_job = Some(Arc::new(job));
        self
    }
}

#[derive(Debug, thiserror::Error)]
#[error("Stripe webhook payload did not contain a non-empty event type")]
struct MissingEventType;

#[async_trait]
impl<C: StripeWebhookCall> ProcessWebhookJob<C> for ProcessStripeWebhookJob<C> {
    async fn dispatch(&self, webhook_call: C) -> Result<(), Error> {
        let event_type = webhook_call
            .stripe_payload()
            .get("type")
            .and_then(Value::as_str)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| Error::Custom(Box::new(MissingEventType)))?
            .to_owned();
        laravel::event::dispatch(StripeWebhookEvent {
            event_type: event_type.clone(),
            webhook_call: webhook_call.clone(),
        })
        .await?;
        if let Some(job) = self
            .jobs
            .get(&event_type.replace('.', "_"))
            .or(self.default_job.as_ref())
        {
            job.dispatch(webhook_call).await?;
        }
        Ok(())
    }
}
