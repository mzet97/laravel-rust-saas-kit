//! Typed organization RBAC (`Role` and `Permission`).
//!
//! Replaces ad-hoc permission strings with exhaustive typed enums so unknown
//! roles or permission names fail closed at compile time or parse time.

use std::fmt;

/// Typed organization role within a tenant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Role {
    /// Organization owner with full tenant control.
    Owner,
    /// Organization administrator.
    Admin,
    /// Billing manager (subscriptions, payment portals, invoices).
    Billing,
    /// Standard organization member (projects and files).
    Member,
    /// Read-only organization viewer.
    Viewer,
}

impl Role {
    /// Parses a persisted role string; unknown values fail closed (`None`).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "owner" => Some(Self::Owner),
            "admin" => Some(Self::Admin),
            "billing" => Some(Self::Billing),
            "member" => Some(Self::Member),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    /// Canonical persisted role slug.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Admin => "admin",
            Self::Billing => "billing",
            Self::Member => "member",
            Self::Viewer => "viewer",
        }
    }

    /// Returns whether this role grants the given typed permission.
    pub fn grants(self, permission: Permission) -> bool {
        use Permission::*;
        match self {
            Self::Owner | Self::Admin => true,
            Self::Billing => matches!(permission, OrganizationRead | BillingRead | BillingManage),
            Self::Member => matches!(
                permission,
                OrganizationRead | ProjectsRead | ProjectsWrite | FilesRead | FilesWrite
            ),
            Self::Viewer => matches!(permission, OrganizationRead | ProjectsRead | FilesRead),
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Typed tenant permissions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Permission {
    /// View organization metadata.
    OrganizationRead,
    /// Manage organization settings.
    OrganizationManage,
    /// Invite new organization members.
    MembersInvite,
    /// Change member roles or remove members.
    MembersManage,
    /// Read billing state and usage.
    BillingRead,
    /// Subscribe, cancel, open billing portal, or issue charges.
    BillingManage,
    /// Read projects.
    ProjectsRead,
    /// Create and delete projects.
    ProjectsWrite,
    /// Read and download stored files.
    FilesRead,
    /// Upload and delete stored files.
    FilesWrite,
    /// Manage API keys and AI provider configuration.
    ApiManage,
    /// Manage outgoing webhook endpoints.
    WebhooksManage,
}

impl Permission {
    /// Parses legacy dotted permission strings into typed `Permission` values.
    /// Unknown permission strings fail closed (`None`).
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim() {
            "organization.read" => Some(Self::OrganizationRead),
            "organization.manage" => Some(Self::OrganizationManage),
            "members.invite" => Some(Self::MembersInvite),
            "members.manage" => Some(Self::MembersManage),
            "billing.read" => Some(Self::BillingRead),
            "billing.manage" => Some(Self::BillingManage),
            "projects.read" => Some(Self::ProjectsRead),
            "projects.write" => Some(Self::ProjectsWrite),
            "files.read" => Some(Self::FilesRead),
            "files.write" => Some(Self::FilesWrite),
            "api.manage" => Some(Self::ApiManage),
            "webhooks.manage" => Some(Self::WebhooksManage),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_roles_and_permissions_fail_closed() {
        assert_eq!(Role::parse("superadmin"), None);
        assert_eq!(Permission::parse("unknown.perm"), None);
    }

    #[test]
    fn viewer_and_billing_cannot_write_projects_or_manage_api() {
        assert!(!Role::Viewer.grants(Permission::ProjectsWrite));
        assert!(!Role::Viewer.grants(Permission::BillingManage));
        assert!(!Role::Billing.grants(Permission::ProjectsWrite));
        assert!(Role::Billing.grants(Permission::BillingManage));
        assert!(!Role::Member.grants(Permission::ApiManage));
        assert!(!Role::Member.grants(Permission::WebhooksManage));
        assert!(Role::Admin.grants(Permission::ApiManage));
        assert!(Role::Owner.grants(Permission::MembersManage));
    }
}
