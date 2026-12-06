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
async fn next_check_at_advances_by_interval(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let _queue = queue::fake();
    let monitor = create!(Monitor::factory() { interval_minutes: 15 }).await?;

    dispatch_due_checks().await?;

    let monitor = Monitor::find_or_fail(monitor.id).await?;
    assert_eq!(monitor.next_check_at, Some(laravel::now().plus(15.minutes()).into()));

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
