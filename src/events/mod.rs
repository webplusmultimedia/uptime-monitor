use laravel::event::Event;

/// Sent after every check so the owner's open pages refresh.
#[derive(Event)]
#[event(broadcast(private = "users.{user_id}.monitors"))]
pub struct MonitorChecked {
    pub user_id: u64,
    pub monitor_id: u64,
}
