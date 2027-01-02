//! Transient authorization records. Only the client and browser receive plaintext credentials.

use laravel::model::model;
use laravel::time::Timestamp;

/// One decision for one browser session and one tenant.
#[model]
pub struct AppConsentRequest {
    /// Internal primary key.
    pub id: i64,
    /// Client registration bound to the authorization.
    pub app_client_id: i64,
    /// User acting within this organization.
    pub user_id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Digest of the short-lived consent handle.
    #[serde(skip)]
    pub handle_hash: String,
    /// Digest binding the decision to the initiating browser session.
    #[serde(skip)]
    pub session_hash: String,
    /// Serialized request and immutable consent preview.
    #[serde(skip)]
    pub details: String,
    /// Deadline for accepting this credential or decision.
    pub expires_at: Timestamp,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// A short-lived code becomes one expiring bearer credential on exchange.
#[model]
pub struct AppAuthorizationCode {
    /// Internal primary key.
    pub id: i64,
    /// Client registration bound to the authorization.
    pub app_client_id: i64,
    /// Installation authorized by the code.
    pub app_installation_id: i64,
    /// Credential generation, incremented on rotation or revocation.
    pub client_generation: i64,
    /// Installation revision selected during consent.
    pub installation_generation: i64,
    /// Digest of the one-time code.
    #[serde(skip)]
    pub code_hash: String,
    /// Digest used to resolve a live bearer token.
    #[serde(skip)]
    pub token_hash: Option<String>,
    /// Digest of the one-use refresh credential.
    #[serde(skip)]
    pub refresh_hash: Option<String>,
    /// Fixed deadline for the consent session, never extended by renewal.
    pub refresh_until: Option<Timestamp>,
    /// S256 challenge bound to the authorization code.
    #[serde(skip)]
    pub code_challenge: String,
    /// Exact OAuth callback registered by the publisher.
    pub redirect_uri: String,
    /// Space-separated capability names.
    pub scopes: String,
    /// Pinned public API version.
    pub api_version: String,
    /// Whether the code has already been redeemed.
    pub exchanged: bool,
    /// Deadline for accepting this credential or decision.
    pub expires_at: Timestamp,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}
