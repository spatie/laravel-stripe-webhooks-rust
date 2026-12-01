//! Stripe signature fixtures computed independently using Python's standard hmac module.

use spatie_laravel_stripe_webhooks::StripeSignatureValidator;

const BODY: &[u8] = br#"{"id":"evt_17", "type":"invoice.paid"}"#;
const HEADER: &str =
    "t=1700000000,v1=c0d177b14202ccc15eb610af3b9ea1258ec3ff5e93ed3c58ea058046776933fd";

#[test]
fn verifies_original_bytes_multiple_rotation_signatures_and_tolerance_boundaries() {
    let validator = StripeSignatureValidator::default();
    for now in [1_699_999_700, 1_700_000_000, 1_700_000_300] {
        assert!(
            validator
                .verify_at(BODY, HEADER, "whsec_fixture", now)
                .unwrap()
        );
    }
    let rotated = format!("{HEADER},v1=invalid,v0=untrusted");
    assert!(
        validator
            .verify_at(BODY, &rotated, "whsec_fixture", 1_700_000_000)
            .unwrap()
    );
    let rotated = HEADER.replace("v1=", "v1=bad,v1=");
    assert!(
        validator
            .verify_at(BODY, &rotated, "whsec_fixture", 1_700_000_000)
            .unwrap()
    );
    for now in [1_699_999_699, 1_700_000_301] {
        assert!(
            !validator
                .verify_at(BODY, HEADER, "whsec_fixture", now)
                .unwrap()
        );
    }
}

#[test]
fn rejects_tampered_bodies_wrong_secrets_and_malformed_headers() {
    let validator = StripeSignatureValidator::default();
    assert!(
        !validator
            .verify_at(
                br#"{"id":"evt_17","type":"invoice.paid"}"#,
                HEADER,
                "whsec_fixture",
                1_700_000_000
            )
            .unwrap()
    );
    assert!(
        !validator
            .verify_at(BODY, HEADER, "whsec_other", 1_700_000_000)
            .unwrap()
    );
    for header in [
        "",
        "t=no,v1=abc",
        "t=1700000000,v0=abc",
        "t=1700000000,v1=zz",
        "t=1700000000,t=1700000000,v1=abc",
        "t=18446744073709551616,v1=abc",
    ] {
        assert!(
            !validator
                .verify_at(BODY, header, "whsec_fixture", 1_700_000_000)
                .unwrap(),
            "{header}"
        );
    }
    assert!(
        validator
            .verify_at(BODY, HEADER, "", 1_700_000_000)
            .is_err()
    );
}

#[test]
fn verification_can_be_disabled_explicitly() {
    let validator = StripeSignatureValidator {
        verify_signature: false,
        ..Default::default()
    };
    assert!(validator.verify_at(b"", "", "", 0).unwrap());
}
