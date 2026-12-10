use laravel::broadcast::Channel;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::validation::{Field, RuleError, ValidationRule};
use serde_json::{Value, json};

use crate::actions::monitors::reset_state;
use crate::events::MonitorChecked;
use crate::models::{Check, Incident, Monitor, MonitorPolicy, MonitorStatus, User};
use crate::support::internal_addresses::is_internal_url;

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct MonitorInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, url.message("L'URL doit commencer par http:// ou https://."), max_length(2048), PublicUrl)]
    pub url: String,
    #[validate(required, CheckInterval)]
    pub interval_minutes: i64,
    #[validate(min_value(100), max_value(599))]
    pub expected_status: Option<i64>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let user_id = user.id;

    Ok(inertia::render(
        "monitors/Index",
        props! {
            monitors => inertia::lazy(async move || monitors_of(user_id).await).live(updates_for(user_id)?),
        },
    ))
}

pub async fn create() -> Page {
    inertia::render("monitors/Create", props! {})
}

pub async fn store(user: Authenticated<User>, Valid(input): Valid<MonitorInput>) -> laravel::Result<Redirect> {
    let monitor = create!(Monitor {
        user: &*user,
        status: MonitorStatus::Pending,
        next_check_at: laravel::now(),
        ..input
    })
    .await?;

    Ok(redirect!(show, &monitor))
}

pub async fn show(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    let monitor_id = monitor.id;

    Ok(inertia::render(
        "monitors/Show",
        props! {
            monitor => inertia::lazy(async move || Monitor::find_or_fail(monitor_id).await).live(updates_of(monitor_id)?),
            uptime => inertia::lazy(async move || uptime_of(monitor_id).await).live(updates_of(monitor_id)?),
            availability => inertia::lazy(async move || availability_of(monitor_id).await).live(updates_of(monitor_id)?),
            checks => inertia::lazy(async move || recent_checks(monitor_id).await).live(updates_of(monitor_id)?),
            incidents => inertia::lazy(async move || recent_incidents(monitor_id).await).live(updates_of(monitor_id)?),
        },
    ))
}

pub async fn edit(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Page> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    Ok(inertia::render("monitors/Edit", props! { monitor }))
}

pub async fn update(
    user: Authenticated<User>,
    mut monitor: Monitor,
    Valid(input): Valid<MonitorInput>,
) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    let target_changed = monitor.url != input.url || monitor.expected_status != input.expected_status;

    update!(monitor { ..input }).await?;

    if target_changed && monitor.is_active {
        reset_state(&mut monitor, MonitorStatus::Pending).await?;
    } else if monitor.is_active {
        // A shorter interval applies now instead of after the old, longer wait.
        let soonest = Timestamp::from(laravel::now().plus(monitor.interval_minutes.minutes()));
        if monitor.next_check_at.is_none_or(|at| at > soonest) {
            update!(monitor {
                next_check_at: laravel::now()
            })
            .await?;
        }
    }

    Ok(redirect!(show, &monitor))
}

pub async fn destroy(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    monitor.delete().await?;

    Ok(redirect!(index))
}

/// Pages refresh their data whenever one of the user's monitors is checked.
fn updates_of(monitor_id: u64) -> laravel::Result<Vec<inertia::LiveListener>> {
    Ok(inertia::on_channel::<MonitorChecked>(Channel::private(format!(
        "monitors.{monitor_id}"
    ))?))
}

fn updates_for(user_id: u64) -> laravel::Result<Vec<inertia::LiveListener>> {
    Ok(inertia::on_channel::<MonitorChecked>(Channel::private(format!(
        "users.{user_id}.monitors"
    ))?))
}

async fn monitors_of(user_id: u64) -> laravel::Result<Vec<Monitor>> {
    Monitor::query()
        .filter(Monitor::user_id.eq(user_id))
        .order_by(Monitor::name.asc())
        .get()
        .await
}

async fn uptime_of(monitor_id: u64) -> laravel::Result<Value> {
    let monitor = Monitor::find_or_fail(monitor_id).await?;

    Ok(json!({
        "day": monitor.uptime(24.hours()).await?,
        "week": monitor.uptime(7.days()).await?,
        "month": monitor.uptime(30.days()).await?,
    }))
}

async fn availability_of(monitor_id: u64) -> laravel::Result<Value> {
    let monitor = Monitor::find_or_fail(monitor_id).await?;
    let availability = monitor.availability().await?;

    Ok(json!({
        "bars": availability.bars.iter().map(|bar| json!({
            "start": bar.start,
            "checks": bar.checks,
            "up": bar.up,
        })).collect::<Vec<_>>(),
        "incidents": availability.incidents,
        "down_seconds": availability.down_seconds,
    }))
}

async fn recent_checks(monitor_id: u64) -> laravel::Result<Vec<Value>> {
    let since = Timestamp::from(laravel::now().minus(24.hours()));
    let checks = Check::query()
        .filter(Check::monitor_id.eq(monitor_id) & Check::checked_at.ge(since))
        .order_by(Check::checked_at.asc())
        .get()
        .await?;

    Ok(checks
        .into_iter()
        .map(|check| {
            json!({
                "checked_at": check.checked_at,
                "response_time_ms": check.response_time_ms,
                "is_up": check.is_up,
            })
        })
        .collect())
}

async fn recent_incidents(monitor_id: u64) -> laravel::Result<Vec<Value>> {
    let incidents = Incident::query()
        .filter(Incident::monitor_id.eq(monitor_id))
        .order_by(Incident::started_at.desc())
        .limit(20)
        .get()
        .await?;

    Ok(incidents
        .into_iter()
        .map(|incident| {
            json!({
                "id": incident.id,
                "started_at": incident.started_at,
                "resolved_at": incident.resolved_at,
                "duration_seconds": incident.duration_seconds(),
                "cause": incident.cause,
            })
        })
        .collect())
}

pub const INTERVALS: [i64; 3] = [1, 5, 15];

struct CheckInterval;

impl ValidationRule for CheckInterval {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        let minutes = field.value.and_then(|value| match value.as_number() {
            Some(number) => number.as_i64(),
            None => value.as_str().and_then(|text| text.parse().ok()),
        });

        match minutes {
            Some(minutes) if INTERVALS.contains(&minutes) => Ok(()),
            _ => Err(field.reject("L'intervalle doit être de 1, 5 ou 15 minutes.")),
        }
    }
}

struct PublicUrl;

impl ValidationRule for PublicUrl {
    async fn validate(&self, field: &Field<'_>) -> Result<(), RuleError> {
        match field.value.and_then(|value| value.as_str()) {
            Some(url) if is_internal_url(url) => {
                Err(field.reject("Les adresses internes au serveur ne peuvent pas être surveillées."))
            }
            _ => Ok(()),
        }
    }
}
