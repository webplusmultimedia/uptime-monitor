use app::jobs::CheckMonitor;
use app::models::{Check, Monitor, MonitorStatus};
use laravel::http::client;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn checks_of(monitor: &Monitor) -> laravel::Result<Vec<Check>> {
    Check::query().filter(Check::monitor_id.eq(monitor.id)).get().await
}

#[laravel::test]
async fn successful_check_records_up(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let monitor = create!(Monitor::factory() { status: MonitorStatus::Pending }).await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let checks = checks_of(&monitor).await?;
    assert_eq!(checks.len(), 1);
    assert!(checks[0].is_up);
    assert_eq!(checks[0].status_code, Some(200));
    assert!(checks[0].response_time_ms.is_some());
    assert_eq!(checks[0].error, None);

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);
    assert!(monitor.last_checked_at.is_some());
    assert!(monitor.last_response_time_ms.is_some());

    Ok(())
}

#[laravel::test]
async fn redirect_counts_as_up_without_expected_status(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 302);
    let monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    assert!(checks_of(&monitor).await?[0].is_up);

    Ok(())
}

#[laravel::test]
async fn server_error_records_down_with_code(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 500);
    let monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let check = &checks_of(&monitor).await?[0];
    assert!(!check.is_up);
    assert_eq!(check.status_code, Some(500));
    assert!(check.error.as_deref().is_some_and(|error| error.contains("500")));

    Ok(())
}

#[laravel::test]
async fn connection_error_records_down_with_message(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", client::failed_connection());
    let monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let check = &checks_of(&monitor).await?[0];
    assert!(!check.is_up);
    assert_eq!(check.status_code, None);
    assert!(check.error.as_deref().is_some_and(|error| !error.is_empty()));

    Ok(())
}

#[laravel::test]
async fn expected_status_must_match_exactly(app: Application) -> laravel::Result<()> {
    let _http = client::fake()
        .with("moved.example.com", 301)
        .with("ok.example.com", 200);
    let moved = create!(Monitor::factory() { url: "https://moved.example.com", expected_status: 301 }).await?;
    let ok = create!(Monitor::factory() { url: "https://ok.example.com", expected_status: 301 }).await?;

    app.job(CheckMonitor { monitor_id: moved.id }).await.assert_succeeded();
    app.job(CheckMonitor { monitor_id: ok.id }).await.assert_succeeded();

    assert!(checks_of(&moved).await?[0].is_up);
    assert!(!checks_of(&ok).await?[0].is_up);

    Ok(())
}

#[laravel::test]
async fn first_failure_keeps_status_second_sets_down(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();
    let after_one = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(after_one.status, MonitorStatus::Up);
    assert_eq!(after_one.consecutive_failures, 1);

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();
    let after_two = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(after_two.status, MonitorStatus::Down);
    assert_eq!(after_two.consecutive_failures, 2);

    Ok(())
}

#[laravel::test]
async fn success_resets_failures(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let monitor = Monitor::factory().down().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.status, MonitorStatus::Up);
    assert_eq!(monitor.consecutive_failures, 0);

    Ok(())
}

#[laravel::test]
async fn deleted_or_paused_monitor_is_skipped(app: Application) -> laravel::Result<()> {
    let http = client::fake();
    let paused = Monitor::factory().paused().create().await?;
    let deleted = Monitor::factory().create().await?;
    let deleted_id = deleted.id;
    deleted.delete().await?;

    app.job(CheckMonitor { monitor_id: paused.id }).await.assert_succeeded();
    app.job(CheckMonitor { monitor_id: deleted_id })
        .await
        .assert_succeeded();

    http.assert_sent_count(0);
    app.assert_database_count("checks", 0).await;
    assert_eq!(Monitor::find_or_fail(paused.id).await?.status, MonitorStatus::Paused);

    Ok(())
}

#[laravel::test]
async fn check_broadcasts_monitor_checked_to_owner_and_monitor_channels(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let broadcasts = laravel::broadcast::fake();
    let monitor = Monitor::factory().create().await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let owner_channel = format!("private-users.{}.monitors", monitor.user_id);
    let monitor_channel = format!("private-monitors.{}", monitor.id);
    broadcasts.assert_broadcasted_where::<app::events::MonitorChecked>(|event| {
        event.channels == [owner_channel.as_str(), monitor_channel.as_str()]
            && event.payload["monitor_id"] == monitor.id
    });

    Ok(())
}

#[laravel::test]
async fn check_is_skipped_while_another_check_of_the_same_monitor_runs(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 200);
    let monitor = Monitor::factory().create().await?;
    let name = format!("check-monitor:{}", monitor.id);
    let lock = laravel::cache::lock(&name, 30.seconds())?;
    assert!(lock.acquire().await?);

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    lock.release().await?;
    app.assert_database_count("checks", 0).await;

    Ok(())
}

#[laravel::test]
async fn internal_address_is_refused_without_a_request(app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*", 200);
    let monitor = create!(Monitor::factory() { url: "http://127.0.0.1:6379" }).await?;

    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();

    let check = &checks_of(&monitor).await?[0];
    assert!(!check.is_up);
    assert_eq!(check.error.as_deref(), Some("Adresse interne refusée"));
    http.assert_nothing_sent();

    Ok(())
}
