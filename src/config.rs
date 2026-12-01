use std::{collections::BTreeMap, fmt, sync::Arc};

use spatie_laravel_webhook_client::{
    DatabaseWebhookCallModel, Error, WebhookConfig, WebhookProcessor,
};

use crate::{ProcessStripeWebhookJob, StripeSignatureValidator, StripeWebhookProfile};

/// Typed Stripe settings; every webhook-client policy remains replaceable.
#[derive(Clone)]
pub struct Config {
    /// Default endpoint and swappable signature validator, profile and response.
    pub webhook: WebhookConfig,
    /// Additional endpoint signing secrets, selected explicitly by route.
    pub signing_secrets: BTreeMap<String, String>,
    /// Application-owned event jobs and optional default job.
    pub jobs: ProcessStripeWebhookJob,
}

impl Default for Config {
    fn default() -> Self {
        Self::new("")
    }
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("webhook", &self.webhook)
            .field(
                "signing_secret_names",
                &self.signing_secrets.keys().collect::<Vec<_>>(),
            )
            .field("jobs", &self.jobs)
            .finish()
    }
}

impl Config {
    /// Configure Stripe signature verification and duplicate filtering.
    pub fn new(signing_secret: impl Into<String>) -> Self {
        let mut webhook = WebhookConfig::new("stripe", signing_secret);
        webhook.signature_header_name = "Stripe-Signature".into();
        webhook.signature_validator = Arc::new(StripeSignatureValidator::default());
        webhook.webhook_profile = Arc::new(StripeWebhookProfile);
        Self {
            webhook,
            signing_secrets: BTreeMap::new(),
            jobs: ProcessStripeWebhookJob::default(),
        }
    }

    /// Select a secret without falling back for unknown Connect endpoints.
    /// Use the returned settings with `WebhookProcessor::new` for a custom model.
    pub fn webhook_config(&self, endpoint: Option<&str>) -> Result<WebhookConfig, Error> {
        let mut webhook = self.webhook.clone();
        if let Some(endpoint) = endpoint {
            webhook.signing_secret = self
                .signing_secrets
                .get(endpoint)
                .ok_or_else(|| Error::ConfigNotFound(endpoint.into()))?
                .clone();
        }
        Ok(webhook)
    }

    /// Compose the default stored model with the configured event jobs.
    pub fn processor(&self) -> WebhookProcessor<DatabaseWebhookCallModel, ProcessStripeWebhookJob> {
        WebhookProcessor::new(
            self.webhook.clone(),
            DatabaseWebhookCallModel,
            self.jobs.clone(),
        )
    }

    /// Compose an endpoint for a named signing secret.
    pub fn processor_for(
        &self,
        endpoint: &str,
    ) -> Result<WebhookProcessor<DatabaseWebhookCallModel, ProcessStripeWebhookJob>, Error> {
        Ok(WebhookProcessor::new(
            self.webhook_config(Some(endpoint))?,
            DatabaseWebhookCallModel,
            self.jobs.clone(),
        ))
    }
}
