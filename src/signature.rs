use std::time::{Duration, SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use laravel::http::Request;
use sha2::Sha256;
use spatie_laravel_webhook_client::{Error, SignatureValidator, WebhookConfig};

/// Verify Stripe's timestamped HMAC-SHA256 signature over the original body.
#[derive(Clone, Debug)]
pub struct StripeSignatureValidator {
    /// Disable only for local development. Defaults to true.
    pub verify_signature: bool,
    /// Maximum absolute timestamp difference. Defaults to five minutes.
    pub tolerance: Duration,
}

impl Default for StripeSignatureValidator {
    fn default() -> Self {
        Self {
            verify_signature: true,
            tolerance: Duration::from_secs(300),
        }
    }
}

impl StripeSignatureValidator {
    /// Verify at a supplied Unix timestamp, including every `v1` rotation signature.
    ///
    /// The timestamp is seconds since the Unix epoch. Both stale and future
    /// timestamps outside the tolerance are rejected.
    pub fn verify_at(
        &self,
        body: &[u8],
        header: &str,
        secret: &str,
        now: u64,
    ) -> Result<bool, Error> {
        if !self.verify_signature {
            return Ok(true);
        }
        if secret.is_empty() {
            return Err(Error::SigningSecretNotSet);
        }
        let mut timestamps = header
            .split(',')
            .filter_map(|part| part.trim().strip_prefix("t="));
        let Some(timestamp) = timestamps.next() else {
            return Ok(false);
        };
        if timestamps.next().is_some()
            || timestamp.is_empty()
            || !timestamp.bytes().all(|b| b.is_ascii_digit())
        {
            return Ok(false);
        }
        let Ok(seconds) = timestamp.parse::<u64>() else {
            return Ok(false);
        };
        if now.abs_diff(seconds) > self.tolerance.as_secs() {
            return Ok(false);
        }
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes())
            .map_err(|error| Error::Custom(Box::new(error)))?;
        mac.update(timestamp.as_bytes());
        mac.update(b".");
        mac.update(body);
        for signature in header
            .split(',')
            .filter_map(|part| part.trim().strip_prefix("v1="))
        {
            if let Ok(signature) = hex::decode(signature)
                && mac.clone().verify_slice(&signature).is_ok()
            {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

impl SignatureValidator for StripeSignatureValidator {
    fn is_valid(&self, request: &Request, config: &WebhookConfig) -> Result<bool, Error> {
        if !self.verify_signature {
            return Ok(true);
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|error| Error::Custom(Box::new(error)))?
            .as_secs();
        self.verify_at(
            request.content().ok_or(Error::BodyUnavailable)?,
            request
                .header(&*config.signature_header_name)
                .unwrap_or_default(),
            &config.signing_secret,
            now,
        )
    }
}
