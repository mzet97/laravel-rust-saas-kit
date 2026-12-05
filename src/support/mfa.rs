//! TOTP and recovery-code primitives for interactive session authentication.

use sha2::{Digest, Sha256};
use totp_rs::{Builder, Secret};

/// Generate a TOTP setup secret and its authenticator provisioning URI.
pub fn new_totp(account: &str) -> Result<(String, String), String> {
    let totp = Builder::new()
        .with_account_name(account)
        .with_issuer(Some("Laravel Rust SaaS Kit"))
        .build()
        .map_err(|error| error.to_string())?;
    let secret = totp.secret().to_base32();
    let uri = totp.to_url().map_err(|error| error.to_string())?;

    Ok((secret, uri))
}

/// Return the accepted TOTP step for a code at the given Unix timestamp.
pub fn matching_step(secret: &str, account: &str, code: &str, timestamp: u64) -> Option<u64> {
    let secret = Secret::try_from_base32(secret).ok()?;
    let totp = Builder::new()
        .with_secret(secret)
        .with_account_name(account)
        .with_issuer(Some("Laravel Rust SaaS Kit"))
        .build()
        .ok()?;

    totp.check(code, timestamp)
}

/// Generate one-time recovery codes for a new enrollment.
pub fn recovery_codes() -> Vec<String> {
    (0..8).map(|_| Secret::generate().to_base32()).collect()
}

/// Normalize and hash a recovery code before storage or comparison.
pub fn recovery_code_hash(code: &str) -> String {
    let normalized = code
        .chars()
        .filter(|character| *character != '-')
        .flat_map(char::to_uppercase)
        .collect::<String>();
    hex::encode(Sha256::digest(normalized.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn totp_accepts_a_code_once_per_step_and_recovery_codes_are_hashed() {
        let (secret, _) = new_totp("person@example.test").unwrap();
        let code = matching_totp(&secret, "person@example.test", 1_700_000_001);

        assert_eq!(
            matching_step(&secret, "person@example.test", &code, 1_700_000_002),
            Some(56_666_666)
        );
        assert_eq!(
            matching_step(&secret, "person@example.test", "000000", 1_700_000_002),
            None
        );
        assert_eq!(recovery_code_hash("abcd-efgh"), recovery_code_hash("ABCDEFGH"));
        assert_ne!(recovery_code_hash("abcdefgh"), "abcdefgh");
    }

    fn matching_totp(secret: &str, account: &str, timestamp: u64) -> String {
        let raw = Secret::try_from_base32(secret).unwrap();
        Builder::new()
            .with_secret(raw)
            .with_account_name(account)
            .with_issuer(Some("Laravel Rust SaaS Kit"))
            .build()
            .unwrap()
            .generate(timestamp)
            .to_string()
    }
}
