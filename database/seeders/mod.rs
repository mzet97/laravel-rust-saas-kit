//! Database seeders (`KIT-REV-01`).
//!
//! Demo seeding is strictly disabled in `APP_ENV=production` unless
//! `DEMO_MODE=true` is explicitly opted into. The synthetic demo account
//! (`demo@example.com`) never receives `is_platform_admin = true`.

use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

fn demo_seeding_allowed() -> bool {
    let app_env = std::env::var("APP_ENV").unwrap_or_else(|_| "local".to_string());
    let demo_mode = std::env::var("DEMO_MODE")
        .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE"))
        .unwrap_or(false);
    app_env != "production" || demo_mode
}

/// Database.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if !demo_seeding_allowed() {
        return Ok(());
    }

    if User::first_where(User::email.eq("test@example.com")).await?.is_none() {
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        })
        .await?;
    }

    // Rich local demo tenant (idempotent, non-privileged: never platform admin).
    #[cfg(feature = "pro")]
    {
        use crate::models::{Organization, OrganizationMembership, Project};

        if User::first_where(User::email.eq("demo@example.com")).await?.is_none() {
            let demo = create!(User {
                name: "Demo User",
                email: "demo@example.com",
                password: "correct-horse-battery",
                is_platform_admin: false,
            })
            .await?;

            let org = create!(Organization {
                name: "Demo Company",
                slug: "demo-company",
                owner_id: demo.id,
            })
            .await?;

            create!(OrganizationMembership {
                organization_id: org.id,
                user_id: demo.id,
                role: "owner",
            })
            .await?;

            for (name, status) in [
                ("Billing migration", "active"),
                ("Customer onboarding", "active"),
                ("Legacy import (paused)", "paused"),
            ] {
                create!(Project {
                    name: name,
                    status: status,
                    user_id: demo.id,
                    organization_id: Some(org.id),
                })
                .await?;
            }
        }
    }

    Ok(())
}
