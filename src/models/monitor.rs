use laravel::auth::{Access, policy};
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::{Span, Timestamp};
use serde::{Deserialize, Serialize};

use crate::models::{Check, Incident, User};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MonitorStatus {
    Pending,
    Up,
    Down,
    Paused,
}

pub struct Availability {
    pub bars: Vec<AvailabilityBar>,
    pub incidents: usize,
    pub down_seconds: i64,
}

pub struct AvailabilityBar {
    pub start: Timestamp,
    pub checks: i64,
    pub up: i64,
}

const AVAILABILITY_HOURS: i64 = 24;
const SECONDS_PER_HOUR: i64 = 3600;

#[model]
pub struct Monitor {
    pub id: u64,
    pub user_id: u64,
    pub name: String,
    pub url: String,
    #[default]
    pub interval_minutes: i64,
    pub expected_status: Option<i64>,
    #[default]
    pub is_active: bool,
    #[default]
    pub status: MonitorStatus,
    #[default]
    pub consecutive_failures: i64,
    pub last_response_time_ms: Option<i64>,
    pub last_checked_at: Option<Timestamp>,
    pub next_check_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub user: BelongsTo<User>,
    #[has_many]
    pub checks: HasMany<Check>,
    #[has_many]
    pub incidents: HasMany<Incident>,
}

impl Monitor {
    /// Share of successful checks over the last `window`, as a percentage with two decimals.
    pub async fn uptime(&self, window: Span) -> laravel::Result<Option<f64>> {
        let since = Timestamp::from(laravel::now().minus(window));
        let in_window = Check::monitor_id.eq(self.id) & Check::checked_at.ge(since);

        let total = Check::query().filter(in_window.clone()).count().await?;
        if total == 0 {
            return Ok(None);
        }
        let up = Check::query().filter(in_window & Check::is_up.eq(true)).count().await?;

        #[expect(clippy::cast_precision_loss, reason = "check counts stay far below 2^52")]
        let share = up as f64 / total as f64 * 100.0;

        Ok(Some((share * 100.0).round() / 100.0))
    }

    /// Checks per hour and incidents over the last 24 hours, aligned on UTC hours.
    pub async fn availability(&self) -> laravel::Result<Availability> {
        let now = laravel::now().timestamp();
        let current_hour = now.as_second().div_euclid(SECONDS_PER_HOUR) * SECONDS_PER_HOUR;
        let window_start = Timestamp::from_second(current_hour - (AVAILABILITY_HOURS - 1) * SECONDS_PER_HOUR)?;

        let checks = Check::query()
            .filter(Check::monitor_id.eq(self.id) & Check::checked_at.ge(window_start))
            .get()
            .await?;

        let mut bars = Vec::with_capacity(AVAILABILITY_HOURS as usize);
        for hour in 0..AVAILABILITY_HOURS {
            bars.push(AvailabilityBar {
                start: Timestamp::from_second(window_start.as_second() + hour * SECONDS_PER_HOUR)?,
                checks: 0,
                up: 0,
            });
        }

        for check in checks {
            let offset = check.checked_at.as_second() - window_start.as_second();
            let index = (offset / SECONDS_PER_HOUR).clamp(0, AVAILABILITY_HOURS - 1) as usize;
            bars[index].checks += 1;
            if check.is_up {
                bars[index].up += 1;
            }
        }

        let incidents = Incident::query()
            .filter(Incident::monitor_id.eq(self.id) & Incident::started_at.le(now))
            .filter(Incident::resolved_at.is_null() | Incident::resolved_at.ge(window_start))
            .get()
            .await?;

        let mut overlapping = 0;
        let mut down_seconds = 0;
        for incident in incidents {
            overlapping += 1;
            let resolved_at = incident.resolved_at.unwrap_or(now);
            let from = incident.started_at.max(window_start);
            let to = resolved_at.min(now);
            down_seconds += (to.as_second() - from.as_second()).max(0);
        }

        Ok(Availability {
            bars,
            incidents: overlapping,
            down_seconds,
        })
    }
}

pub struct MonitorPolicy;

#[policy]
impl MonitorPolicy {
    pub fn manage(user: &User, monitor: &Monitor) -> Access {
        if user.id == monitor.user_id {
            Access::allow()
        } else {
            Access::deny_as_not_found()
        }
    }
}

#[factory(Monitor)]
pub struct MonitorFactory;

impl MonitorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Monitor> {
        create!(Monitor {
            user: User::factory(),
            name: fake.company(),
            url: fake.url(),
            interval_minutes: 5,
            status: MonitorStatus::Up,
            next_check_at: laravel::now(),
        })
    }

    pub fn down(self) -> Self {
        self.state(|monitor, _| monitor.status(MonitorStatus::Down).consecutive_failures(2))
    }

    pub fn paused(self) -> Self {
        self.state(|monitor, _| monitor.is_active(false).status(MonitorStatus::Paused))
    }
}
