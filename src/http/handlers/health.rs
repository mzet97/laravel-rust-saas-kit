use laravel::prelude::*;
use serde_json::json;

pub async fn live() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok" }))
}

pub async fn ready() -> Json<serde_json::Value> {
    // Readiness deep checks (DB/Redis) are wired with the Compose stack;
    // until then readiness mirrors liveness and must not claim DB health.
    Json(json!({ "status": "ok", "checks": { "process": "up" } }))
}
