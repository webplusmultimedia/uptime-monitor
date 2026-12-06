use app::http::handlers::{password_reset_links, sessions};
use app::models::User;
use laravel::auth::ResetPasswordEmail;
use laravel::mail;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn reset_link_is_sent_for_known_email(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().create().await?;

    app.post("/forgot-password")
        .from(&route!(password_reset_links::create)?)
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect_back()
        .assert_session_has(
            "status",
            "Si un compte existe pour cette adresse, un lien vient d'y être envoyé.",
        );

    mail.assert_queued_where::<ResetPasswordEmail>(|queued| queued.has_to(&user.email));

    Ok(())
}

#[laravel::test]
async fn unknown_email_gets_same_response(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();

    app.post("/forgot-password")
        .from(&route!(password_reset_links::create)?)
        .form([("email", "nobody@example.com")])
        .await
        .assert_redirect_back()
        .assert_session_has(
            "status",
            "Si un compte existe pour cette adresse, un lien vient d'y être envoyé.",
        );

    mail.assert_not_sent::<ResetPasswordEmail>();

    Ok(())
}

#[laravel::test]
async fn password_can_be_reset_with_valid_token(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = create!(User::factory() { password: "old-password" }).await?;

    app.post("/forgot-password")
        .form([("email", user.email.as_str())])
        .await
        .assert_redirect();

    let emails = mail.queued::<ResetPasswordEmail>();
    let token = &emails[0].mailable().token;

    app.post("/reset-password")
        .form([
            ("token", token.as_str()),
            ("email", user.email.as_str()),
            ("password", "new-password"),
            ("password_confirmation", "new-password"),
        ])
        .await
        .assert_redirect_to(route!(sessions::create)?);

    app.post("/login")
        .form([("email", user.email.as_str()), ("password", "new-password")])
        .await
        .assert_authenticated_as(&user);

    Ok(())
}
