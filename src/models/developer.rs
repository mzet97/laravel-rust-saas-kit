//! Host-owned registration and installation state.
use laravel::model::model;
use laravel::time::Timestamp;

/// A verified manager enrolled in a publishing organization.
#[model(table = "developer_accounts")]
pub struct DeveloperAccount {
    /// Internal primary key.
    pub id: i64,
    /// User acting within this organization.
    pub user_id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// A publisher's app registration shared by its releases.
#[model(table = "developer_apps")]
pub struct DeveloperApp {
    /// Internal primary key.
    pub id: i64,
    /// Publishing organization.
    pub developer_org_id: i64,
    /// Display name within the organization.
    pub name: String,
    /// Private or public distribution.
    pub visibility: String,
    /// Service or agent application.
    pub kind: String,
    /// Current lifecycle state.
    pub status: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// An environment-specific confidential OAuth client.
#[model(table = "app_clients")]
pub struct AppClient {
    /// Internal primary key.
    pub id: i64,
    /// Registered application.
    pub app_id: i64,
    /// Development or production client environment.
    pub environment: String,
    /// Public OAuth client identifier.
    pub client_id: String,
    /// Digest of the one-time-displayed client secret.
    #[serde(skip)]
    pub secret_hash: String,
    /// Exact OAuth callback registered by the publisher.
    pub redirect_uri: String,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Immutable app terms with an independent publication status.
#[model(table = "app_releases")]
pub struct AppRelease {
    /// Internal primary key.
    pub id: i64,
    /// Registered application.
    pub app_id: i64,
    /// Publisher-assigned release number.
    pub version: i64,
    /// Pinned public API version.
    pub api_version: String,
    /// Space-separated capability names.
    pub scopes: String,
    /// Current lifecycle state.
    pub status: String,
    /// Publisher's description of this release.
    pub description: String,
    /// Gross amount in currency minor units.
    pub price_minor: i64,
    /// Three-letter uppercase currency code.
    pub currency: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Explicit installation boundary within a tenant.
#[model(table = "app_branches")]
pub struct AppBranch {
    /// Internal primary key.
    pub id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Display name within the organization.
    pub name: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Links a dedicated test tenant to its sponsor.
#[model(table = "app_sandboxes")]
pub struct AppSandbox {
    /// Internal primary key.
    pub id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Publishing organization.
    pub developer_org_id: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Current tenant authorization for a client and branch.
#[model(table = "app_installations")]
pub struct AppInstallation {
    /// Internal primary key.
    pub id: i64,
    /// Registered application.
    pub app_id: i64,
    /// Client registration bound to the authorization.
    pub app_client_id: i64,
    /// Immutable release selected by the manager.
    pub release_id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Branch within the installing organization.
    pub branch_id: i64,
    /// User who approved this generation.
    pub approved_by: i64,
    /// Space-separated capability names.
    pub scopes: String,
    /// Current lifecycle state.
    pub status: String,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Bounded per-installation quota and usage totals.
#[model(table = "app_request_counters")]
pub struct AppRequestCounter {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Unix minute containing the most recent counted request.
    pub minute: i64,
    /// Requests in the recorded minute.
    pub requests: i64,
    /// Cumulative counted requests across minute windows.
    pub total: i64,
    /// Requests refused by the installation scope or quota checks.
    pub denied: i64,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Idempotent proposal requiring an explicit manager decision.
#[model(table = "app_actions")]
pub struct AppAction {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Registered business action name.
    pub action: String,
    /// Caller retry key within this installation generation.
    #[serde(skip)]
    pub idempotency_key: String,
    /// Exact arguments presented for approval.
    #[serde(skip)]
    pub input: String,
    /// Bounded action result, or JSON null before execution.
    #[serde(skip)]
    pub output: String,
    /// Current lifecycle state.
    pub status: String,
    /// Manager who approved or denied the proposal.
    pub decided_by: Option<i64>,
    /// Whether the approval transaction still needs to record its event.
    pub event_pending: bool,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// Example host mutation produced by an approved action.
#[model(table = "app_notes")]
pub struct AppNote {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Proposal that authorizes the mutation.
    pub action_id: i64,
    /// Approved note text.
    pub body: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}

/// A launch surface registered by an installed app.
#[model(table = "app_extensions")]
pub struct AppExtension {
    /// Internal primary key.
    pub id: i64,
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Host-defined extension point.
    pub point: String,
    /// Display text shown to the manager.
    pub label: String,
    /// Relative path on the registered external origin.
    pub path: String,
    /// Time the record was created.
    pub created_at: Timestamp,
    /// Time of the latest change.
    pub updated_at: Timestamp,
}
