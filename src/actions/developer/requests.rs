//! Business mutations are evaluated by the host only after a manager approves the exact arguments.
use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use serde_json::{Value, json};

use super::{events, grant};
use crate::actions::audit;
use crate::models::developer::{AppAction, AppInstallation};
use crate::support::developer::{ApprovedAction, Grant, host};

/// Project the result without exposing the private request or retry key.
pub fn public(action: &AppAction) -> Value {
    json!({"id":action.id,"action":action.action,"status":action.status,"output":serde_json::from_str::<Value>(&action.output).unwrap_or(Value::Null)})
}

/// Submit an idempotent action for human approval.
pub async fn propose(actor: &Grant, name: &str, input: Value, key: &str) -> laravel::Result<Value> {
    let action = host().action_named(name).or_abort(404)?;
    if !actor.allows(action.scope) {
        laravel::abort!(403);
    }
    if !input.is_object()
        || input.to_string().len() > 8192
        || !(action.validate)(&input)
        || key.trim().is_empty()
        || key.len() > 100
    {
        laravel::abort!(422, "Invalid action arguments or idempotency key.");
    }
    let serialized = input.to_string();
    let installation_id = actor.installation_id;
    let generation = actor.generation;
    db::transaction(async |_| {
        let current = AppInstallation::query()
            .filter(
                AppInstallation::id.eq(installation_id)
                    & AppInstallation::generation.eq(generation)
                    & AppInstallation::status.eq("active"),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(401)?;
        let live = grant(current.id, current.generation).await?.or_abort(401)?;
        if !live.allows("actions.invoke") || !live.allows(action.scope) {
            laravel::abort!(403);
        }
        if let Some(prior) = AppAction::first_where(
            AppAction::installation_id.eq(installation_id)
                & AppAction::generation.eq(generation)
                & AppAction::idempotency_key.eq(key),
        )
        .await?
        {
            if prior.action != name || prior.input != serialized {
                laravel::abort!(409, "Idempotency key already bound.");
            }
            return Ok(public(&prior));
        }
        let record = create!(AppAction {
            installation_id,
            generation,
            action: name,
            idempotency_key: key,
            input: serialized,
            output: "null",
            status: "pending",
            decided_by: None::<i64>,
            event_pending: false,
        })
        .await?;
        audit::record(
            None,
            Some(live.organization_id),
            "app.action.proposed",
            "app_action",
            Some(record.id),
        )
        .await?;
        Ok(public(&record))
    })
    .await
}

/// Caller must resolve the session's manager before entering. Lock the installation before the proposal.
pub async fn decide(organization_id: i64, user_id: i64, id: i64, approve: bool) -> laravel::Result<Value> {
    let candidate = AppAction::find(id).await?.or_abort(404)?;
    db::transaction(async |_| {
        super::registry::lock_manager(organization_id, user_id).await?;
        let installation = AppInstallation::query()
            .filter(
                AppInstallation::id.eq(candidate.installation_id)
                    & AppInstallation::organization_id.eq(organization_id),
            )
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        let mut proposal = AppAction::query()
            .filter(AppAction::id.eq(id))
            .lock_for_update()
            .first()
            .await?
            .or_abort(404)?;
        if proposal.status != "pending" || installation.generation != proposal.generation {
            laravel::abort!(409, "Stale proposal.");
        }
        let actor = grant(installation.id, proposal.generation).await?.or_abort(403)?;
        let action = host().action_named(&proposal.action).or_abort(404)?;
        let input = serde_json::from_str::<Value>(&proposal.input).map_err(|_| laravel::abort(422))?;
        if !actor.allows("actions.invoke") || !actor.allows(action.scope) || !(action.validate)(&input) {
            laravel::abort!(403);
        }
        let (status, output, log) = if approve {
            let result = (action.execute)(ApprovedAction {
                grant: actor.clone(),
                action_id: id,
                manager_id: user_id,
                input,
            })
            .await?;
            let output = result.to_string();
            if !result.is_object() || output.len() > 16384 {
                laravel::abort!(422, "Action response is too large.");
            }
            ("completed", output, "app.action.approved")
        } else {
            ("denied", "null".to_owned(), "app.action.denied")
        };
        update!(proposal {
            status: status,
            output: output,
            decided_by: Some(user_id),
            event_pending: approve
        })
        .await?;
        audit::record(Some(user_id), Some(organization_id), log, "app_action", Some(id)).await?;
        if approve {
            publish(&actor, &proposal).await?;
        }
        Ok(public(&proposal))
    })
    .await
}

async fn publish(actor: &Grant, action: &AppAction) -> laravel::Result<()> {
    events::emit_for(
        actor,
        "action.completed",
        &format!("action-{}", action.id),
        json!({"id":action.id,"action":action.action,"status":action.status}),
    )
    .await?;
    update!(AppAction::query().filter(AppAction::id.eq(action.id)){event_pending:false}).await?;
    Ok(())
}
