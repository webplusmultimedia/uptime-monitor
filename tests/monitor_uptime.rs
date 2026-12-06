use app::models::{Check, Monitor};
use laravel::testing::prelude::*;

#[laravel::test]
async fn uptime_is_share_of_successful_checks(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let monitor = Monitor::factory().create().await?;
    let recent = laravel::now().minus(1.hours());
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(recent.clone().into())
        .count(3)
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(recent.into())
        .create()
        .await?;

    assert_eq!(monitor.uptime(24.hours()).await?, Some(75.0));

    Ok(())
}

#[laravel::test]
async fn uptime_ignores_checks_outside_window(app: Application) -> laravel::Result<()> {
    app.freeze_second();
    let monitor = Monitor::factory().create().await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .at(laravel::now().minus(1.hours()).into())
        .create()
        .await?;
    Check::factory()
        .down()
        .for_(Check::monitor, &monitor)
        .at(laravel::now().minus(2.days()).into())
        .create()
        .await?;

    assert_eq!(monitor.uptime(24.hours()).await?, Some(100.0));
    assert_eq!(monitor.uptime(7.days()).await?, Some(50.0));

    Ok(())
}

#[laravel::test]
async fn uptime_is_none_without_checks(_app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;

    assert_eq!(monitor.uptime(24.hours()).await?, None);

    Ok(())
}

#[laravel::test]
async fn uptime_is_rounded_to_two_decimals(_app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    Check::factory()
        .for_(Check::monitor, &monitor)
        .count(2)
        .create()
        .await?;
    Check::factory().down().for_(Check::monitor, &monitor).create().await?;

    assert_eq!(monitor.uptime(24.hours()).await?, Some(66.67));

    Ok(())
}
