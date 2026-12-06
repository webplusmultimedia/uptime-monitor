use laravel::model::update;
use laravel::prelude::*;
use laravel::time::{RoundMode, Timestamp, Unit, ZonedDateTimeRound};

use crate::jobs::CheckMonitor;
use crate::models::{Check, Incident, Monitor, MonitorStatus};

pub const CHECK_RETENTION_DAYS: i64 = 30;

pub async fn dispatch_due_checks() -> laravel::Result<usize> {
    let now = laravel::now();
    // Ticks start a few seconds late, by a varying amount: scheduling from the start of the
    // minute keeps a 1-minute monitor due at the very next tick.
    let tick = now.round(ZonedDateTimeRound::new().smallest(Unit::Minute).mode(RoundMode::Trunc))?;
    let due = Monitor::query()
        .filter(Monitor::is_active.eq(true) & Monitor::next_check_at.le(Timestamp::from(now)))
        .get()
        .await?;

    for mut monitor in due.iter().cloned() {
        update!(monitor {
            next_check_at: tick.plus(monitor.interval_minutes.minutes())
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

pub async fn open_incident(monitor: &Monitor) -> laravel::Result<Option<Incident>> {
    Incident::query()
        .filter(Incident::monitor_id.eq(monitor.id) & Incident::resolved_at.is_null())
        .first()
        .await
}

/// Starts the monitor over without alerting: used when it is paused, resumed or retargeted.
pub async fn reset_state(monitor: &mut Monitor, status: MonitorStatus) -> laravel::Result<()> {
    let now = laravel::now();

    if let Some(mut incident) = open_incident(monitor).await? {
        update!(incident {
            resolved_at: now.clone()
        })
        .await?;
    }

    update!(monitor {
        status,
        is_active: status != MonitorStatus::Paused,
        consecutive_failures: 0,
        next_check_at: now,
    })
    .await
}
