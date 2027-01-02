//! Static capabilities of this host. Extensions have no way to register code over HTTP.
use std::collections::{BTreeMap, BTreeSet};
use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;

use laravel::http::client::reqwest::Url;
use serde_json::Value;

use crate::config::developer::Developer;

/// Effective authority resolved from the active installation.
#[derive(Clone, Debug)]
pub struct Grant {
    /// Installation that defines the tenant and permission boundary.
    pub installation_id: i64,
    /// Organization owning this record.
    pub organization_id: i64,
    /// Branch within the installing organization.
    pub branch_id: i64,
    /// Registered application.
    pub app_id: i64,
    /// Revision used to invalidate stale authority.
    pub generation: i64,
    /// Space-separated capability names.
    pub scopes: String,
    /// Pinned public API version.
    pub api_version: String,
    /// Service or agent application.
    pub kind: String,
    /// Development or production client environment.
    pub environment: String,
}

impl Grant {
    /// Check for an exact scope in this grant.
    pub fn allows(&self, scope: &str) -> bool {
        self.scopes.split_ascii_whitespace().any(|s| s == scope)
    }
}

/// The trusted host receives only the approved arguments and resolved authority.
pub struct ApprovedAction {
    /// Revalidated installation authority.
    pub grant: Grant,
    /// Proposal that authorizes the mutation.
    pub action_id: i64,
    /// User authorizing execution.
    pub manager_id: i64,
    /// Exact arguments presented for approval.
    pub input: Value,
}

/// Asynchronous business result returned to an authorized installation.
pub type Execution = Pin<Box<dyn Future<Output = laravel::Result<Value>> + Send>>;
/// Host callback with a required scope and argument validator.
pub struct Action {
    /// Additional permission required by this business action.
    pub scope: &'static str,
    /// Checks the input at proposal and execution time.
    pub validate: fn(&Value) -> bool,
    /// Runs inside the manager's approval transaction.
    pub execute: fn(ApprovedAction) -> Execution,
}

/// Trusted, read-only lookup against the host's local settlement records.
/// A missing, refunded or unconfirmed payment must return false.
pub type SettlementCheck =
    fn(crate::models::app_market::AppMarketEntitlement) -> Pin<Box<dyn Future<Output = laravel::Result<bool>> + Send>>;

/// Host registry assembled at startup and then shared immutably.
#[derive(Default)]
pub struct Capabilities {
    platform_bps: u16,
    settlement: Option<SettlementCheck>,
    scopes: BTreeSet<&'static str>,
    actions: BTreeMap<&'static str, Action>,
    events: BTreeMap<&'static str, &'static str>,
    points: BTreeMap<&'static str, &'static str>,
}

static HOST: OnceLock<Capabilities> = OnceLock::new();

fn identifier(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 80
        && name
            .bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'.' | b'_' | b'-'))
}

impl Capabilities {
    /// Start with the built-in scopes, note action, topic and home extension.
    pub fn kit() -> Self {
        let mut host = Self {
            platform_bps: 1000,
            ..Self::default()
        };
        for scope in [
            "installation.read",
            "actions.invoke",
            "events.manage",
            "events.read",
            "extensions.read",
            "extensions.write",
        ] {
            host.scope(scope);
        }
        host.event("action.completed", "events.read");
        host.extension("installation.home", "extensions.read");
        host.action(
            "installation.note",
            Action {
                scope: "actions.invoke",
                validate: |v| {
                    v.as_object().is_some_and(|object| {
                        object.len() == 1
                            && object
                                .get("text")
                                .and_then(Value::as_str)
                                .is_some_and(|text| !text.trim().is_empty() && text.len() <= 500)
                    })
                },
                execute: |request| {
                    Box::pin(async move {
                        use crate::models::developer::AppNote;
                        use laravel::model::create;
                        let text = request.input["text"].as_str().unwrap_or_default();
                        let note = create!(AppNote {
                            installation_id: request.grant.installation_id,
                            action_id: request.action_id,
                            body: text,
                        })
                        .await?;
                        Ok(serde_json::json!({"note_id":note.id}))
                    })
                },
            },
        );
        host
    }

    /// Require host confirmation in addition to manager approval for paid production access.
    /// Do not charge or contact a payment gateway during authorization.
    pub fn require_settlement(&mut self, check: SettlementCheck) {
        assert!(self.settlement.replace(check).is_none(), "duplicate settlement check");
    }

    /// Evaluate a previously validated approval against the configured host policy.
    pub(crate) async fn settled(
        &self,
        approval: crate::models::app_market::AppMarketEntitlement,
    ) -> laravel::Result<bool> {
        match self.settlement {
            Some(check) => check(approval).await,
            None => Ok(true),
        }
    }

    /// Set the example allocation before installation. No charge is made.
    pub fn platform_share_bps(&mut self, bps: u16) {
        assert!(bps <= 10_000, "platform share exceeds 100 percent");
        self.platform_bps = bps;
    }

    pub(crate) fn allocation(&self, gross: i64) -> Option<(i64, i64)> {
        if gross < 0 {
            return None;
        }
        let platform = (i128::from(gross) * i128::from(self.platform_bps) / 10_000) as i64;
        Some((platform, gross - platform))
    }

    /// Invalid configuration fails at startup, before the first authorization.
    pub fn scope(&mut self, name: &'static str) {
        assert!(
            identifier(name) && self.scopes.insert(name),
            "invalid or duplicate app scope"
        );
    }
    /// Register a topic and the permission required to receive it.
    pub fn event(&mut self, topic: &'static str, scope: &'static str) {
        assert!(
            identifier(topic) && self.scopes.contains(scope) && self.events.insert(topic, scope).is_none(),
            "invalid or duplicate event"
        );
    }
    /// Register a named surface and the scope required to use it.
    pub fn extension(&mut self, point: &'static str, scope: &'static str) {
        assert!(
            identifier(point) && self.scopes.contains(scope) && self.points.insert(point, scope).is_none(),
            "invalid or duplicate extension"
        );
    }
    /// Bind a trusted host function to a business action name.
    pub fn action(&mut self, name: &'static str, action: Action) {
        assert!(
            identifier(name) && self.scopes.contains(action.scope) && self.actions.insert(name, action).is_none(),
            "invalid or duplicate business action"
        );
    }
    /// Freeze this host registry before creating the application.
    pub fn install(self) {
        assert!(
            HOST.set(self).is_ok(),
            "configure capabilities once before creating the application"
        );
    }
    /// List recognized scopes in deterministic order.
    pub fn scope_names(&self) -> Vec<&'static str> {
        self.scopes.iter().copied().collect()
    }
    /// List actions allowed by this installation's scopes.
    pub fn action_names(&self, grant: &Grant) -> Vec<&'static str> {
        self.actions
            .iter()
            .filter(|(_, a)| grant.allows(a.scope))
            .map(|(&name, _)| name)
            .collect()
    }
    /// Find a registered action by its exact name.
    pub fn action_named(&self, name: &str) -> Option<&Action> {
        self.actions.get(name)
    }
    /// Look up the scope needed to use an extension point.
    pub fn extension_scope(&self, point: &str) -> Option<&'static str> {
        self.points.get(point).copied()
    }
}

/// Return the configured host or initialize the built-in defaults.
pub fn host() -> &'static Capabilities {
    HOST.get_or_init(Capabilities::kit)
}

/// Look up the read scope required by this topic.
pub fn event_scope(topic: &str) -> Option<&'static str> {
    host().events.get(topic).copied()
}

/// Test whether the requested API version is supported.
pub fn supports_version(version: &str) -> bool {
    matches!(version, "v1" | "v2")
}

/// Check a nonempty set of known, distinct permissions.
pub fn valid_scopes(scopes: &str) -> bool {
    let mut seen = BTreeSet::new();
    !scopes.is_empty()
        && scopes.len() <= 2048
        && scopes.split(' ').all(|s| host().scopes.contains(s) && seen.insert(s))
        && seen.len() <= 32
}

/// Accept only the configured local test receiver.
pub fn local_callback(url: &str) -> bool {
    let config = laravel::config();
    matches!(config.app.env.as_str(), "local" | "testing")
        && config.section::<Developer>().local_webhook.as_deref() == Some(url)
        && Url::parse(url).is_ok_and(|u| {
            u.scheme() == "http"
                && u.host_str() == Some("127.0.0.1")
                && u.port().is_some_and(|p| p >= 1024)
                && u.path() == "/webhook"
                && u.query().is_none()
                && u.fragment().is_none()
                && u.username().is_empty()
                && u.password().is_none()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn allocation_conserves_minor_units() {
        let mut host = Capabilities::kit();
        assert_eq!(host.allocation(1001), Some((100, 901)));
        assert_eq!(host.allocation(-1), None);
        for bps in [0, 1, 1234, 9999, 10000] {
            host.platform_share_bps(bps);
            for gross in [0, 1, 1001, i64::MAX] {
                let (platform, developer) = host.allocation(gross).unwrap();
                assert_eq!(platform + developer, gross);
                assert_eq!(i128::from(platform), i128::from(gross) * i128::from(bps) / 10000);
            }
        }
    }

    #[test]
    #[should_panic(expected = "platform share exceeds")]
    fn reject_invalid_share() {
        Capabilities::kit().platform_share_bps(10001);
    }

    #[test]
    fn permissions_are_exact_and_fail_closed() {
        assert!(valid_scopes("events.read installation.read"));
        for bad in [
            "",
            "*",
            "installation.reads",
            "events.read events.read",
            " events.read",
            "events.read\nactions.invoke",
        ] {
            assert!(!valid_scopes(bad));
        }
        assert_eq!(event_scope("action.completed"), Some("events.read"));
        assert_eq!(event_scope("unknown"), None);
        assert!(!supports_version("latest"));
    }
    #[test]
    fn consumers_can_register_capabilities_without_editing_the_runtime() {
        let mut caps = Capabilities::kit();
        caps.scope("demo.change");
        caps.action(
            "demo.change",
            Action {
                scope: "demo.change",
                validate: Value::is_object,
                execute: |a| Box::pin(async move { Ok(a.input) }),
            },
        );
        caps.event("demo.changed", "demo.change");
        caps.extension("demo.sidebar", "demo.change");
        assert!(caps.action_named("demo.change").is_some());
        assert_eq!(caps.extension_scope("demo.sidebar"), Some("demo.change"));
        assert_eq!(caps.events["demo.changed"], "demo.change");
    }
}
