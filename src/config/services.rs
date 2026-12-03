use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

/// Stripe credentials (test or live). Read through the framework's
/// typed config — never std::env, which the framework does not populate
/// from .env. Secrets are never logged.
#[derive(Debug, Clone, Section)]
pub struct Stripe {
    #[env("STRIPE_SECRET_KEY")]
    pub secret_key: Option<String>,

    #[env("STRIPE_PUBLISHABLE_KEY")]
    pub publishable_key: Option<String>,

    #[env("STRIPE_WEBHOOK_SECRET")]
    pub webhook_secret: Option<String>,

    #[env("STRIPE_BASE_URL")]
    pub base_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Asaas {
    #[env("ASAAS_API_KEY")]
    pub api_key: Option<String>,

    #[env("ASAAS_BASE_URL")]
    pub base_url: Option<String>,
}

/// Merchant-of-record product page (Gumroad). When unset, the landing
/// falls back to the download/early-access path — never a dead checkout.
#[derive(Debug, Clone, Section)]
pub struct Commerce {
    #[env("GUMROAD_PRODUCT_URL")]
    pub gumroad_url: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct Ai {
    #[env("AI_PROVIDER")]
    pub provider: Option<String>,

    #[env("AI_BASE_URL")]
    pub base_url: Option<String>,

    #[env("AI_API_KEY")]
    pub api_key: Option<String>,

    #[env("AI_MODEL")]
    pub model: Option<String>,
}
