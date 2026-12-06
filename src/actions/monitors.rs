use laravel::model::update;
use laravel::prelude::*;
use laravel::time::Timestamp;

use crate::jobs::CheckMonitor;
use crate::models::{Check, Monitor};

pub const CHECK_RETENTION_DAYS: i64 = 30;

pub async fn dispatch_due_checks() -> laravel::Result<usize> {
    let now = laravel::now();
    let due = Monitor::query()
        .filter(Monitor::is_active.eq(true) & Monitor::next_check_at.le(Timestamp::from(now.clone())))
        .get()
        .await?;

    for mut monitor in due.iter().cloned() {
        update!(monitor {
            next_check_at: now.plus(monitor.interval_minutes.minutes())
        })
        .await?;
        CheckMonitor { monitor_id: monitor.id }.dispatch().await?;
    }

    Ok(due.len())
}

pub async fn prune_old_checks() -> laravel::Result<u64> {
    let cutoff = Timestamp::from(laravel::now().minus(CHECK_RETENTION_DAYS.days()));

    Check::query().filter(Check::checked_at.lt(cutoff)).delete().await
}
