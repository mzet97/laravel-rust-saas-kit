use laravel::auth::Auth;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;
use crate::support::mfa as mfa_support;

/// Session key for the user awaiting MFA.
pub const MFA_PENDING_USER_KEY: &str = "mfa.pending_user_id";
/// Session key for the requested remember-login setting.
pub const MFA_REMEMBER_KEY: &str = "mfa.remember";
/// Session key marking completed MFA for the current login.
pub const MFA_VERIFIED_KEY: &str = "mfa.verified";

#[laravel::input]
#[validate(anyone)]
/// One-time TOTP or recovery code.
pub struct MfaCode {
    #[validate(required, max_length(64))]
    /// Code.
    pub code: String,
}

/// Show TOTP enrollment.
pub async fn setup(session: Session) -> laravel::Result<Page> {
    let mut user = pending_user(&session).await?;
    if user.mfa_enabled {
        laravel::abort!(404);
    }

    let (secret, provisioning_uri) = match user.mfa_secret_encrypted.as_deref() {
        Some(encrypted) => {
            let secret = laravel::crypt::decrypt_string(encrypted)?;
            let (_, uri) = totp_details(&secret, &user.email)?;
            (secret, uri)
        }
        None => {
            let (secret, uri) = match mfa_support::new_totp(&user.email) {
                Ok(values) => values,
                Err(_) => laravel::abort!(500, "Could not create MFA enrollment."),
            };
            let secret_encrypted = laravel::crypt::encrypt_string(&secret)?;
            laravel::model::update!(user {
                mfa_secret_encrypted: Some(secret_encrypted)
            })
            .await?;
            (secret, uri)
        }
    };

    Ok(inertia::render(
        "auth/MfaSetup",
        props! { secret, "provisioningUri" => provisioning_uri },
    )
    .encrypt_history(true)
    .with_header("cache-control", "no-store, private"))
}

/// Complete TOTP enrollment and issue one-time recovery codes.
pub async fn store(auth: Auth<User>, session: Session, Valid(form): Valid<MfaCode>) -> laravel::Result<Page> {
    let user = pending_user(&session).await?;
    if user.mfa_enabled {
        laravel::abort!(404);
    }

    let secret = encrypted_totp_secret(&user)?;
    let timestamp = match u64::try_from(laravel::now().timestamp().as_second()) {
        Ok(timestamp) => timestamp,
        Err(_) => laravel::abort!(500, "System clock is invalid."),
    };
    let Some(step) = mfa_support::matching_step(&secret, &user.email, &form.code, timestamp) else {
        crate::actions::audit::record(Some(user.id), None, "auth.mfa_failed", "user", Some(user.id)).await?;
        laravel::validation::invalid!(code => "The authentication code is invalid or expired.");
    };
    let step = match i64::try_from(step) {
        Ok(step) => step,
        Err(_) => laravel::abort!(500, "Authentication counter is invalid."),
    };
    let user_id = user.id;
    let recovery_codes = mfa_support::recovery_codes();

    db::transaction(async |tx| {
        let updated = db::query!(
            tx,
            "UPDATE users SET mfa_enabled = true, mfa_last_step = {step}, updated_at = CURRENT_TIMESTAMP WHERE id = {user_id} AND mfa_enabled = false AND mfa_last_step IS NULL"
        )
        .update()
        .await?;
        if updated != 1 {
            laravel::abort!(422, "This authentication code was already used.");
        }

        for code in &recovery_codes {
            let code_hash = mfa_support::recovery_code_hash(code);
            db::query!(tx, "INSERT INTO mfa_recovery_codes (user_id, code_hash, created_at, updated_at) VALUES ({user_id}, {code_hash}, CURRENT_TIMESTAMP, CURRENT_TIMESTAMP)")
                .insert()
                .await?;
        }

        Ok(())
    })
    .await?;

    crate::actions::audit::record(Some(user.id), None, "auth.mfa_enabled", "user", Some(user.id)).await?;
    complete_session(&auth, &session, &user).await?;

    Ok(
        inertia::render("auth/MfaRecoveryCodes", props! { "recoveryCodes" => recovery_codes })
            .encrypt_history(true)
            .with_header("cache-control", "no-store, private"),
    )
}

/// Show the MFA challenge.
pub async fn challenge(session: Session) -> laravel::Result<Page> {
    let user = pending_user(&session).await?;
    if !user.mfa_enabled {
        laravel::abort!(404);
    }

    Ok(inertia::render("auth/MfaChallenge", props! {}))
}

/// Verify a TOTP or consume a recovery code.
pub async fn verify(auth: Auth<User>, session: Session, Valid(form): Valid<MfaCode>) -> laravel::Result<Redirect> {
    let user = pending_user(&session).await?;
    if !user.mfa_enabled {
        return Ok(Redirect::to("/mfa/setup"));
    }

    let secret = encrypted_totp_secret(&user)?;
    let timestamp = match u64::try_from(laravel::now().timestamp().as_second()) {
        Ok(timestamp) => timestamp,
        Err(_) => laravel::abort!(500, "System clock is invalid."),
    };
    let used_recovery_code = if let Some(step) = mfa_support::matching_step(&secret, &user.email, &form.code, timestamp)
    {
        let step = match i64::try_from(step) {
            Ok(step) => step,
            Err(_) => laravel::abort!(500, "Authentication counter is invalid."),
        };
        if !accept_totp_step(user.id, step).await? {
            crate::actions::audit::record(Some(user.id), None, "auth.mfa_failed", "user", Some(user.id)).await?;
            laravel::validation::invalid!(code => "The authentication code has already been used.");
        }
        false
    } else if !consume_recovery_code(user.id, &form.code).await? {
        crate::actions::audit::record(Some(user.id), None, "auth.mfa_failed", "user", Some(user.id)).await?;
        laravel::validation::invalid!(code => "The authentication code is invalid or expired.");
    } else {
        true
    };

    if used_recovery_code {
        crate::actions::audit::record(Some(user.id), None, "auth.mfa_recovery_used", "user", Some(user.id)).await?;
    }

    complete_session(&auth, &session, &user).await?;

    Ok(Redirect::to("/dashboard"))
}

async fn pending_user(session: &Session) -> laravel::Result<User> {
    let Some(user_id) = session.get::<i64>(MFA_PENDING_USER_KEY) else {
        laravel::abort!(401, "Complete password authentication first.");
    };

    User::find_or_fail(user_id).await
}

fn encrypted_totp_secret(user: &User) -> laravel::Result<String> {
    let Some(secret) = user.mfa_secret_encrypted.as_deref() else {
        laravel::abort!(500, "MFA enrollment is incomplete.");
    };

    laravel::crypt::decrypt_string(secret)
}

fn totp_details(secret: &str, account: &str) -> laravel::Result<(String, String)> {
    let decoded = match totp_rs::Secret::try_from_base32(secret) {
        Ok(secret) => secret,
        Err(_) => laravel::abort!(500, "MFA enrollment data is invalid."),
    };
    let totp = match totp_rs::Builder::new()
        .with_secret(decoded)
        .with_account_name(account)
        .with_issuer(Some("Laravel Rust SaaS Kit"))
        .build()
    {
        Ok(totp) => totp,
        Err(_) => laravel::abort!(500, "MFA enrollment data is invalid."),
    };

    let uri = match totp.to_url() {
        Ok(uri) => uri,
        Err(_) => laravel::abort!(500, "MFA enrollment data is invalid."),
    };

    Ok((secret.to_string(), uri))
}

async fn accept_totp_step(user_id: i64, step: i64) -> laravel::Result<bool> {
    let accepted = db::query!("UPDATE users SET mfa_last_step = {step}, updated_at = CURRENT_TIMESTAMP WHERE id = {user_id} AND mfa_enabled = true AND (mfa_last_step IS NULL OR mfa_last_step < {step})")
        .update()
        .await?;

    Ok(accepted == 1)
}

async fn consume_recovery_code(user_id: i64, code: &str) -> laravel::Result<bool> {
    let code_hash = mfa_support::recovery_code_hash(code);
    let consumed = db::query!("UPDATE mfa_recovery_codes SET used_at = CURRENT_TIMESTAMP, updated_at = CURRENT_TIMESTAMP WHERE user_id = {user_id} AND code_hash = {code_hash} AND used_at IS NULL")
        .update()
        .await?;

    Ok(consumed == 1)
}

async fn complete_session(auth: &Auth<User>, session: &Session, user: &User) -> laravel::Result<()> {
    let remember = session.get::<bool>(MFA_REMEMBER_KEY).unwrap_or(false);
    auth.login(user).remember(remember).await?;
    session.regenerate()?;
    session.forget(MFA_PENDING_USER_KEY);
    session.forget(MFA_REMEMBER_KEY);
    session.put(MFA_VERIFIED_KEY, true);
    crate::actions::audit::record(Some(user.id), None, "auth.login", "session", None).await?;

    Ok(())
}
