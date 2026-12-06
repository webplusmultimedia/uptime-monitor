use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Field, RuleError, ValidationRule};

use crate::models::{Monitor, MonitorPolicy, MonitorStatus, User};

#[laravel::input(fills = Monitor)]
#[validate(authenticated)]
pub struct MonitorInput {
    #[validate(required, max_length(100))]
    pub name: String,
    #[validate(required, url.message("L'URL doit commencer par http:// ou https://."), max_length(2048))]
    pub url: String,
    #[validate(required, CheckInterval)]
    pub interval_minutes: i64,
    #[validate(min_value(100), max_value(599))]
    pub expected_status: Option<i64>,
}

#[laravel::auth::page(home)]
pub async fn index(user: Authenticated<User>) -> laravel::Result<Page> {
    let monitors = Monitor::query()
        .filter(Monitor::user_id.eq(user.id))
        .order_by(Monitor::name.asc())
        .get()
        .await?;

    Ok(inertia::render("monitors/Index", props! { monitors }))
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

    Ok(inertia::render("monitors/Show", props! { monitor }))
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
        update!(monitor {
            status: MonitorStatus::Pending,
            consecutive_failures: 0,
            next_check_at: laravel::now(),
        })
        .await?;
    }

    Ok(redirect!(show, &monitor))
}

pub async fn destroy(user: Authenticated<User>, monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    monitor.delete().await?;

    Ok(redirect!(index))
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
