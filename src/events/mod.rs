use laravel::event::Event;

/// Sent after every check: the owner's list refreshes on the first channel, a monitor's page on the second.
#[derive(Event)]
#[event(broadcast(private = "users.{user_id}.monitors", private = "monitors.{monitor_id}"))]
pub struct MonitorChecked {
    pub user_id: u64,
    pub monitor_id: u64,
}
