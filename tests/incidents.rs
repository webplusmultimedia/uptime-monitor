use app::jobs::CheckMonitor;
use app::mail::{MonitorDown, MonitorRecovered};
use app::models::{Check, Incident, Monitor, User};
use laravel::http::client;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

async fn incidents_of(monitor: &Monitor) -> laravel::Result<Vec<Incident>> {
    Incident::query()
        .filter(Incident::monitor_id.eq(monitor.id))
        .get()
        .await
}

async fn run(app: &Application, monitor: &Monitor) {
    app.job(CheckMonitor { monitor_id: monitor.id })
        .await
        .assert_succeeded();
}

#[laravel::test]
async fn incident_opens_on_second_failure_and_mails_owner(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 503);
    let mail = mail::fake();
    let owner = create!(User::factory() { email: "owner@example.com" }).await?;
    let monitor = create!(Monitor::factory() { name: "Blog", user: &owner }).await?;

    run(&app, &monitor).await;
    assert!(incidents_of(&monitor).await?.is_empty());
    mail.assert_nothing_sent();

    run(&app, &monitor).await;
    let incidents = incidents_of(&monitor).await?;
    assert_eq!(incidents.len(), 1);
    assert_eq!(incidents[0].resolved_at, None);
    assert!(incidents[0].cause.contains("503"));

    mail.assert_queued_where::<MonitorDown>(|queued| {
        queued.has_to("owner@example.com") && queued.subject() == "Blog est hors ligne"
    });

    Ok(())
}

#[laravel::test]
async fn incident_starts_at_first_failure(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let _http = client::fake().with("*", 500);
    let _mail = mail::fake();
    let monitor = Monitor::factory().create().await?;

    run(&app, &monitor).await;
    let first = Check::query()
        .filter(Check::monitor_id.eq(monitor.id))
        .first_or_fail()
        .await?;
    app.travel(1.minutes());
    run(&app, &monitor).await;

    assert_eq!(incidents_of(&monitor).await?[0].started_at, first.checked_at);

    Ok(())
}

#[laravel::test]
async fn third_failure_does_not_open_another_incident_nor_mail(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", 500);
    let mail = mail::fake();
    let monitor = Monitor::factory().create().await?;

    run(&app, &monitor).await;
    run(&app, &monitor).await;
    run(&app, &monitor).await;

    assert_eq!(incidents_of(&monitor).await?.len(), 1);
    mail.assert_queued_times::<MonitorDown>(1);

    Ok(())
}

#[laravel::test]
async fn success_resolves_incident_and_mails_recovery(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let _http = client::fake().with("*", client::sequence().push(500).push(500).push(200));
    let mail = mail::fake();
    let owner = create!(User::factory() { email: "owner@example.com" }).await?;
    let monitor = create!(Monitor::factory() { name: "Blog", user: &owner }).await?;

    run(&app, &monitor).await;
    app.travel(1.minutes());
    run(&app, &monitor).await;
    app.travel(11.minutes());
    run(&app, &monitor).await;

    let incident = &incidents_of(&monitor).await?[0];
    assert!(incident.resolved_at.is_some());
    assert_eq!(incident.duration_seconds(), Some(12 * 60));

    mail.assert_queued_where::<MonitorRecovered>(|queued| {
        queued.has_to("owner@example.com") && queued.subject() == "Blog est de nouveau en ligne (après 12 min)"
    });

    Ok(())
}

#[laravel::test]
async fn single_failure_then_success_sends_nothing(app: Application) -> laravel::Result<()> {
    let _http = client::fake().with("*", client::sequence().push(500).push(200));
    let mail = mail::fake();
    let monitor = Monitor::factory().create().await?;

    run(&app, &monitor).await;
    run(&app, &monitor).await;

    assert!(incidents_of(&monitor).await?.is_empty());
    mail.assert_nothing_sent();

    Ok(())
}
