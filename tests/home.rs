use app::http::handlers::{monitors, sessions};
use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn guests_visiting_home_are_sent_to_login(app: Application) -> laravel::Result<()> {
    app.get("/").await.assert_redirect_to(route!(sessions::create)?);

    Ok(())
}

#[laravel::test]
async fn users_visiting_home_are_sent_to_monitors(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(monitors::index)?);

    Ok(())
}
