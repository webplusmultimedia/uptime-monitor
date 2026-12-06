use laravel::prelude::*;

use crate::actions::monitors::reset_state;
use crate::http::handlers::monitors;
use crate::models::{Monitor, MonitorPolicy, MonitorStatus, User};

pub async fn store(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    reset_state(&mut monitor, MonitorStatus::Paused).await?;

    Ok(redirect!(monitors::show, &monitor))
}

pub async fn destroy(user: Authenticated<User>, mut monitor: Monitor) -> laravel::Result<Redirect> {
    user.authorize(MonitorPolicy::manage, &monitor).await?;

    reset_state(&mut monitor, MonitorStatus::Pending).await?;

    Ok(redirect!(monitors::show, &monitor))
}
