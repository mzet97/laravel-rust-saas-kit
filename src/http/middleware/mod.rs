mod handle_inertia_requests;

use laravel::auth::Auth;
use laravel::http::middleware::Throttle;
use laravel::http::{IntoResponse, Next, Redirect, Response, middleware};
use laravel::prelude::*;

pub use handle_inertia_requests::HandleInertiaRequests;

/// Require TOTP enrollment and verification before interactive web access.
#[middleware]
pub async fn require_mfa(
    auth: Auth<crate::models::User>,
    session: Session,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    let path = request.path();
    if is_public_path(path) {
        return Ok(next.run(request).await);
    }

    let user = match auth.user().await? {
        Some(user) => Some(user),
        None => match session.get::<i64>(crate::http::handlers::mfa::MFA_PENDING_USER_KEY) {
            Some(user_id) => crate::models::User::find(user_id).await?,
            None => None,
        },
    };
    let Some(user) = user else {
        return Ok(next.run(request).await);
    };

    if session.get::<bool>(crate::http::handlers::mfa::MFA_VERIFIED_KEY) == Some(true) {
        return Ok(next.run(request).await);
    }

    if session.get::<i64>(crate::http::handlers::mfa::MFA_PENDING_USER_KEY) != Some(user.id) {
        auth.logout().await?;
        return Ok(Redirect::to("/login").into_response());
    }

    let destination = if user.mfa_enabled {
        "/mfa/challenge"
    } else {
        "/mfa/setup"
    };
    if path == destination || path == "/logout" {
        return Ok(next.run(request).await);
    }

    Ok(Redirect::to(destination).into_response())
}

/// Add an account-scoped limit to MFA guesses in addition to the route's IP limit.
#[middleware]
pub async fn throttle_mfa(session: Session, request: Request, next: Next) -> laravel::Result<Response> {
    let account = session
        .get::<i64>(crate::http::handlers::mfa::MFA_PENDING_USER_KEY)
        .map(|user_id| format!("user:{user_id}"))
        .unwrap_or_else(|| "no-pending-user".to_string());

    Throttle::per(5, 10.minutes())
        .bucket("mfa-account")
        .by(account)
        .handle(request, next)
        .await
}

fn is_public_path(path: &str) -> bool {
    matches!(
        path,
        "/" | "/features"
            | "/docs"
            | "/login"
            | "/register"
            | "/logout"
            | "/broadcasting/auth"
            | "/forgot-password"
            | "/reset-password"
            | "/verify-email"
            | "/health/live"
            | "/health/ready"
    ) || path.starts_with("/docs/")
        || path.starts_with("/verify-email/")
        || path.starts_with("/reset-password/")
}

/// Example middleware.
#[middleware]
pub async fn example_middleware(request: Request, next: Next) -> Response {
    next.run(request).await
}

/// Baseline security headers (SPEC-025 slice). The framework already
/// sends X-Frame-Options and X-Content-Type-Options; this adds CSP,
/// Referrer-Policy and Permissions-Policy without breaking Inertia/Vite.
#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let mut response = next.run(request).await;

    let headers = response.headers_mut();
    headers.insert(
        "content-security-policy",
        "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline' https://fonts.bunny.net; font-src 'self' https://fonts.bunny.net; script-src 'self'; connect-src 'self'"
            .parse()
            .unwrap(),
    );
    headers.insert("referrer-policy", "strict-origin-when-cross-origin".parse().unwrap());
    headers.insert(
        "permissions-policy",
        "camera=(), microphone=(), geolocation=()".parse().unwrap(),
    );

    response
}
