use app::http::handlers::monitor_pauses;
use app::models::{Monitor, MonitorStatus, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_pause_and_resume(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().down().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.post(route!(monitor_pauses::store, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_redirect();

    let paused = Monitor::find_or_fail(monitor.id).await?;
    assert!(!paused.is_active);
    assert_eq!(paused.status, MonitorStatus::Paused);
    assert_eq!(paused.consecutive_failures, 0);

    app.delete(route!(monitor_pauses::destroy, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_redirect();

    let resumed = Monitor::find_or_fail(monitor.id).await?;
    assert!(resumed.is_active);
    assert_eq!(resumed.status, MonitorStatus::Pending);
    assert!(resumed.next_check_at.is_some_and(|at| at <= laravel::now().into()));

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_pause_a_monitor(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let stranger = User::factory().create().await?;

    app.post(route!(monitor_pauses::store, &monitor)?)
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert!(Monitor::find_or_fail(monitor.id).await?.is_active);

    Ok(())
}

#[laravel::test]
async fn pausing_closes_open_incident_without_mail(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let monitor = Monitor::factory().down().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    let incident = app::models::Incident::factory()
        .for_(app::models::Incident::monitor, &monitor)
        .create()
        .await?;

    app.post(route!(monitor_pauses::store, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_redirect();

    let incident = app::models::Incident::find_or_fail(incident.id).await?;
    assert!(incident.resolved_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn other_users_cannot_resume_a_monitor(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().paused().create().await?;
    let stranger = User::factory().create().await?;

    app.delete(route!(monitor_pauses::destroy, &monitor)?)
        .acting_as(&stranger)
        .await
        .assert_not_found();

    assert!(!Monitor::find_or_fail(monitor.id).await?.is_active);

    Ok(())
}
