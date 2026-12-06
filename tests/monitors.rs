use app::http::handlers::monitors;
use app::models::{Monitor, MonitorStatus, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_see_only_their_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let mine = Monitor::factory().for_(Monitor::user, &user).create().await?;
    Monitor::factory().create().await?;

    app.get("/monitors")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("monitors/Index")
        .has_count("monitors", 1)
        .equals("monitors.0.id", mine.id);

    Ok(())
}

#[laravel::test]
async fn users_can_create_a_monitor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .form([
            ("name", "Blog"),
            ("url", "https://blog.example.com"),
            ("interval_minutes", "5"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect();

    let monitor = Monitor::query()
        .filter(Monitor::user_id.eq(user.id))
        .first_or_fail()
        .await?;
    assert_eq!(monitor.name, "Blog");
    assert_eq!(monitor.url, "https://blog.example.com");
    assert_eq!(monitor.interval_minutes, 5);
    assert_eq!(monitor.expected_status, None);
    assert_eq!(monitor.status, MonitorStatus::Pending);
    assert!(monitor.is_active);
    assert!(monitor.next_check_at.is_some_and(|at| at <= laravel::now().into()));

    Ok(())
}

#[laravel::test]
async fn internal_addresses_cannot_be_monitored(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    for url in ["http://127.0.0.1:6379", "http://localhost/", "http://192.168.1.10"] {
        app.post("/monitors")
            .acting_as(&user)
            .from(&route!(monitors::create)?)
            .form([
                ("name", "Inside"),
                ("url", url),
                ("interval_minutes", "5"),
                ("expected_status", ""),
            ])
            .await
            .assert_redirect_back_with_errors(&["url"]);
    }

    app.assert_database_count("monitors", 0).await;

    Ok(())
}

#[laravel::test]
async fn monitor_input_is_validated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/monitors")
        .acting_as(&user)
        .from(&route!(monitors::create)?)
        .form([
            ("name", ""),
            ("url", "ftp://files.example.com"),
            ("interval_minutes", "7"),
            ("expected_status", "99"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "url", "interval_minutes", "expected_status"]);

    app.assert_database_count("monitors", 0).await;

    Ok(())
}

#[laravel::test]
async fn users_can_update_their_monitor(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&owner)
        .form([
            ("name", "Renommé"),
            ("url", monitor.url.as_str()),
            ("interval_minutes", "15"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect_to(route!(monitors::show, &monitor)?);

    let updated = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(updated.name, "Renommé");
    assert_eq!(updated.interval_minutes, 15);

    Ok(())
}

#[laravel::test]
async fn changing_url_resets_state(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().down().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&owner)
        .form([
            ("name", monitor.name.as_str()),
            ("url", "https://nouveau.example.com"),
            ("interval_minutes", "5"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect();

    let updated = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(updated.status, MonitorStatus::Pending);
    assert_eq!(updated.consecutive_failures, 0);
    assert!(updated.next_check_at.is_some_and(|at| at <= laravel::now().into()));

    Ok(())
}

#[laravel::test]
async fn changing_name_keeps_state(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().down().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&owner)
        .form([
            ("name", "Autre nom"),
            ("url", monitor.url.as_str()),
            ("interval_minutes", "5"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect();

    let updated = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(updated.status, MonitorStatus::Down);
    assert_eq!(updated.consecutive_failures, 2);

    Ok(())
}

#[laravel::test]
async fn users_can_delete_their_monitor(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.delete(route!(monitors::destroy, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_redirect_to(route!(monitors::index)?);

    app.assert_model_missing(&monitor).await;

    Ok(())
}

#[laravel::test]
async fn other_users_monitor_returns_404(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let stranger = User::factory().create().await?;
    let form = [
        ("name", "Volé"),
        ("url", "https://evil.example.com"),
        ("interval_minutes", "5"),
        ("expected_status", ""),
    ];

    app.get(route!(monitors::show, &monitor)?)
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.get(route!(monitors::edit, &monitor)?)
        .acting_as(&stranger)
        .await
        .assert_not_found();
    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&stranger)
        .form(form)
        .await
        .assert_not_found();
    app.delete(route!(monitors::destroy, &monitor)?)
        .acting_as(&stranger)
        .await
        .assert_not_found();

    let untouched = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(untouched.name, monitor.name);

    Ok(())
}

#[laravel::test]
async fn monitor_pages_render(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.get(route!(monitors::create)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Create");
    app.get(route!(monitors::show, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Show")
        .equals("monitor.id", monitor.id);
    app.get(route!(monitors::edit, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Edit")
        .equals("monitor.id", monitor.id);

    Ok(())
}

#[laravel::test]
async fn changing_url_closes_open_incident_without_mail(app: Application) -> laravel::Result<()> {
    let mail = laravel::mail::fake();
    let monitor = Monitor::factory().down().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    let incident = app::models::Incident::factory()
        .for_(app::models::Incident::monitor, &monitor)
        .create()
        .await?;

    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&owner)
        .form([
            ("name", monitor.name.as_str()),
            ("url", "https://nouveau.example.com"),
            ("interval_minutes", "5"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect();

    let incident = app::models::Incident::find_or_fail(incident.id).await?;
    assert!(incident.resolved_at.is_some());
    mail.assert_nothing_sent();

    Ok(())
}

#[laravel::test]
async fn show_page_has_uptime_checks_and_incidents(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    app::models::Check::factory()
        .for_(app::models::Check::monitor, &monitor)
        .count(2)
        .create()
        .await?;
    app::models::Incident::factory()
        .resolved()
        .for_(app::models::Incident::monitor, &monitor)
        .create()
        .await?;

    app.get(route!(monitors::show, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_inertia()
        .component("monitors/Show")
        .equals("uptime.day", 100.0)
        .equals("uptime.week", 100.0)
        .equals("uptime.month", 100.0)
        .has_count("checks", 2)
        .first("checks", |check| {
            check.has("checked_at").has("response_time_ms").has("is_up")
        })
        .has_count("incidents", 1)
        .first("incidents", |incident| incident.has("duration_seconds").etc());

    Ok(())
}

#[laravel::test]
async fn shortening_interval_brings_next_check_forward(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let monitor = laravel::model::create!(Monitor::factory() {
        interval_minutes: 15,
        next_check_at: laravel::now().plus(15.minutes()),
    })
    .await?;
    let owner = User::find_or_fail(monitor.user_id).await?;

    app.put(route!(monitors::update, &monitor)?)
        .acting_as(&owner)
        .form([
            ("name", monitor.name.as_str()),
            ("url", monitor.url.as_str()),
            ("interval_minutes", "1"),
            ("expected_status", ""),
        ])
        .await
        .assert_redirect();

    let updated = Monitor::find_or_fail(monitor.id).await?;
    assert!(
        updated
            .next_check_at
            .is_some_and(|at| at <= laravel::now().plus(1.minutes()).into())
    );

    Ok(())
}

#[laravel::test]
async fn deleting_a_monitor_deletes_its_checks_and_incidents(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    app::models::Check::factory()
        .for_(app::models::Check::monitor, &monitor)
        .create()
        .await?;
    app::models::Incident::factory()
        .for_(app::models::Incident::monitor, &monitor)
        .create()
        .await?;

    app.delete(route!(monitors::destroy, &monitor)?)
        .acting_as(&owner)
        .await
        .assert_redirect();

    app.assert_database_count("checks", 0).await;
    app.assert_database_count("incidents", 0).await;

    Ok(())
}
