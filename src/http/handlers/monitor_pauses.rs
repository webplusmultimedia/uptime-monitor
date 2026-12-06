use laravel::model::update;
use laravel::prelude::*;

use crate::http::handlers::monitors;
use crate::models::{Monitor, MonitorPolicy, MonitorStatus, User};

pub async fn store(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    update!(monitor {
        is_active: false,
        status: MonitorStatus::Paused,
        consecutive_failures: 0,
    })
    .await?;

    Ok(redirect!(monitors::show, &monitor))
}

pub async fn destroy(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    update!(monitor {
        is_active: true,
        status: MonitorStatus::Pending,
        next_check_at: laravel::now(),
    })
    .await?;

    Ok(redirect!(monitors::show, &monitor))
}
