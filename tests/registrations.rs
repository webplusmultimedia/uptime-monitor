use app::http::handlers::{monitors, registrations};
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_register(app: Application) -> laravel::Result<()> {
    let _mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "Ada@Example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_to(route!(monitors::index)?)
        .assert_authenticated();

    app.assert_database_has("users", json!({ "name": "Ada Lovelace", "email": "ada@example.com" }))
        .await;

    Ok(())
}

#[laravel::test]
async fn registration_sends_verification_mail(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/register")
        .form([
            ("name", "Ada Lovelace"),
            ("email", "ada@example.com"),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect();

    mail.assert_queued_where::<VerificationEmail>(|queued| queued.has_to("ada@example.com"));

    Ok(())
}

#[laravel::test]
async fn registration_requires_valid_fields(app: Application) -> laravel::Result<()> {
    app.post("/register")
        .from(&route!(registrations::create)?)
        .form([
            ("name", ""),
            ("email", "not-an-email"),
            ("password", "short"),
            ("password_confirmation", "different"),
        ])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "password"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn email_must_be_unique(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/register")
        .from(&route!(registrations::create)?)
        .form([
            ("name", "Someone"),
            ("email", user.email.as_str()),
            ("password", "secret-password"),
            ("password_confirmation", "secret-password"),
        ])
        .await
        .assert_redirect_back_with_errors(&["email"]);

    Ok(())
}

#[laravel::test]
async fn logged_in_users_cannot_see_register(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.get("/register")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(monitors::index)?);

    Ok(())
}
