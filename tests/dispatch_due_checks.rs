use app::actions::monitors::dispatch_due_checks;
use app::jobs::CheckMonitor;
use app::models::Monitor;
use laravel::model::create;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn only_active_due_monitors_are_dispatched(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let queue = queue::fake();
    let due = Monitor::factory().create().await?;
    create!(Monitor::factory() { next_check_at: laravel::now().plus(3.minutes()) }).await?;
    Monitor::factory().paused().create().await?;

    assert_eq!(dispatch_due_checks().await?, 1);

    queue.assert_pushed_times::<CheckMonitor>(1);
    queue.assert_pushed_where::<CheckMonitor>(|job| job.monitor_id == due.id);

    Ok(())
}

#[laravel::test]
async fn next_check_at_advances_by_interval_from_the_start_of_the_minute(app: Application) -> laravel::Result<()> {
    app.travel_to("2026-12-06T12:00:10Z".parse::<laravel::time::Timestamp>()?);
    let _queue = queue::fake();
    let monitor = create!(Monitor::factory() { interval_minutes: 15 }).await?;

    dispatch_due_checks().await?;

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.next_check_at, Some("2026-12-06T12:15:00Z".parse()?));

    Ok(())
}

#[laravel::test]
async fn second_run_in_same_minute_dispatches_nothing(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let queue = queue::fake();
    Monitor::factory().create().await?;

    assert_eq!(dispatch_due_checks().await?, 1);
    assert_eq!(dispatch_due_checks().await?, 0);

    queue.assert_pushed_times::<CheckMonitor>(1);

    Ok(())
}

#[laravel::test]
async fn monitor_is_due_again_at_next_tick_even_if_that_tick_starts_earlier(app: Application) -> laravel::Result<()> {
    let _queue = queue::fake();
    let started: laravel::time::Timestamp = "2026-12-06T12:00:10Z".parse()?;
    app.travel_to(started);
    create!(Monitor::factory() { interval_minutes: 1, next_check_at: started }).await?;

    assert_eq!(dispatch_due_checks().await?, 1);

    let next_tick: laravel::time::Timestamp = "2026-12-06T12:01:02Z".parse()?;
    app.travel_to(next_tick);
    assert_eq!(dispatch_due_checks().await?, 1);

    Ok(())
}
