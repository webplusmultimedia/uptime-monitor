use app::models::{Monitor, User};
use laravel::testing::prelude::*;

// Channel authorization needs a broadcaster that can sign responses: tests default to `discard`.
fn app_with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "testing"),
            ("REVERB_APP_KEY", "testing-key"),
            ("REVERB_APP_SECRET", "testing-secret"),
        ])
        .create()
}

#[laravel::test(app = app_with_reverb)]
async fn users_can_join_only_their_monitor_channel(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let other = User::factory().create().await?;

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([
            ("socket_id", "1234.5678"),
            ("channel_name", format!("private-users.{}.monitors", user.id).as_str()),
        ])
        .await
        .assert_ok();

    app.post("/broadcasting/auth")
        .acting_as(&user)
        .form([
            ("socket_id", "1234.5678"),
            ("channel_name", format!("private-users.{}.monitors", other.id).as_str()),
        ])
        .await
        .assert_forbidden();

    Ok(())
}

#[laravel::test(app = app_with_reverb)]
async fn users_can_join_only_their_own_monitor_channel(app: Application) -> laravel::Result<()> {
    let monitor = Monitor::factory().create().await?;
    let owner = User::find_or_fail(monitor.user_id).await?;
    let stranger = User::factory().create().await?;
    let channel = format!("private-monitors.{}", monitor.id);

    app.post("/broadcasting/auth")
        .acting_as(&owner)
        .form([("socket_id", "1234.5678"), ("channel_name", channel.as_str())])
        .await
        .assert_ok();

    app.post("/broadcasting/auth")
        .acting_as(&stranger)
        .form([("socket_id", "1234.5678"), ("channel_name", channel.as_str())])
        .await
        .assert_forbidden();

    Ok(())
}
