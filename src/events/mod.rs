use laravel::event::Event;

#[derive(Event)]
pub struct ExampleEvent {
    pub id: u64,
}

/// Broadcast to the owning organization's private channel (SPEC-020).
/// Payload carries only data every org member may see.
#[derive(Event)]
#[event(broadcast(private = "organizations.{organization_id}"))]
pub struct ProjectCreated {
    pub organization_id: i64,
    pub project_id: i64,
    pub name: String,
}

#[derive(Event)]
#[event(broadcast(private = "organizations.{organization_id}"))]
pub struct MemberJoined {
    pub organization_id: i64,
    pub user_id: i64,
}
