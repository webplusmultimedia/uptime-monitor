use app::http::handlers::monitors;
use app::models::{Check, Incident, Monitor, User};
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;

fn at(value: &str) -> Timestamp {
    value.parse().expect("RFC 3339 timestamp")
}

#[laravel::test]
async fn availability_buckets_checks_by_utc_hour(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:10:00Z"))
        .count(2)
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:20:00Z"))
        .create()
        .await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T11:30:00Z"))
        .create()
        .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars.len(), 24);
    assert_eq!(availability.bars[0].start, at("2026-12-08T13:00:00Z"));
    assert_eq!(availability.bars[1].checks, 0);
    assert_eq!(availability.bars[22].checks, 1);
    assert_eq!(availability.bars[22].up, 1);
    assert_eq!(availability.bars[23].checks, 3);
    assert_eq!(availability.bars[23].up, 2);
    assert_eq!(availability.incidents, 0);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}

#[laravel::test]
async fn availability_clamps_boundary_and_future_checks(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T12:00:00Z"))
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T11:59:59Z"))
        .create()
        .await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(at("2026-12-09T13:00:00Z"))
        .create()
        .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars[22].checks, 1);
    assert_eq!(availability.bars[22].up, 0);
    assert_eq!(availability.bars[23].checks, 2);
    assert_eq!(availability.bars[23].up, 2);

    Ok(())
}

#[laravel::test]
async fn availability_clips_incidents_to_the_window(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-08T06:00:00Z"),
        cause: "Code 500 reçu",
    })
    .await?;
    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-07T10:00:00Z"),
        resolved_at: Some(at("2026-12-07T11:00:00Z")),
        cause: "Code 503 reçu",
    })
    .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.incidents, 1);
    assert_eq!(availability.down_seconds, (23 * 3600) + (34 * 60) + 56);

    Ok(())
}

#[laravel::test]
async fn availability_ignores_negative_incident_durations(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-09T11:00:00Z"),
        resolved_at: Some(at("2026-12-09T10:00:00Z")),
        cause: "Donnée incohérente",
    })
    .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.incidents, 1);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}

#[laravel::test]
async fn availability_is_empty_without_checks(_app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.bars.len(), 24);
    assert!(availability.bars.iter().all(|bar| bar.checks == 0 && bar.up == 0));
    assert_eq!(availability.incidents, 0);
    assert_eq!(availability.down_seconds, 0);

    Ok(())
}

#[laravel::test]
async fn the_monitor_page_receives_twenty_four_availability_bars(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    Check::factory().for_(Check::monitor, &monitor).create().await?;

    app.get(route!(monitors::show, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Show")
        .has_count("availability.bars", 24)
        .equals("availability.bars.23.checks", 1);

    Ok(())
}

#[laravel::test]
async fn availability_clamps_future_incident_resolution_to_now(app: Application) -> laravel::Result<()> {
    app.travel_to(at("2026-12-09T12:34:56Z"));
    let monitor = Monitor::factory().create().await?;

    create!(Incident {
        monitor: &monitor,
        started_at: at("2026-12-09T12:00:00Z"),
        resolved_at: Some(at("2026-12-09T18:00:00Z")),
        cause: "Horloge en avance",
    })
    .await?;

    let availability = monitor.availability().await?;

    assert_eq!(availability.incidents, 1);
    assert_eq!(availability.down_seconds, (34 * 60) + 56);

    Ok(())
}
