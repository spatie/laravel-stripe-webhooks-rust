use async_trait::async_trait;
use laravel::http::Request;
use serde_json::Value;
use spatie_laravel_webhook_client::{Error, WebhookCallLookup, WebhookProfile};

/// Ignore event IDs already stored under the `stripe` webhook name.
///
/// This lookup filters sequential redeliveries. Concurrent requests can race;
/// use a custom transactional model/profile for stronger delivery guarantees.
#[derive(Clone, Copy, Debug, Default)]
pub struct StripeWebhookProfile;

#[async_trait]
impl WebhookProfile for StripeWebhookProfile {
    async fn should_process(
        &self,
        request: &Request,
        store: &dyn WebhookCallLookup,
    ) -> Result<bool, Error> {
        let body = request.content().ok_or(Error::BodyUnavailable)?;
        let payload: Value =
            serde_json::from_slice(body).map_err(|error| Error::Custom(Box::new(error)))?;
        let Some(id) = payload
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
        else {
            return Ok(true);
        };
        Ok(!store.exists("stripe", "id", id).await?)
    }
}
