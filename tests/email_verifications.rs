use app::http::handlers::{email_verifications, monitors};
use app::models::User;
use laravel::auth::VerificationEmail;
use laravel::mail;
use laravel::testing::prelude::*;

#[laravel::test]
async fn unverified_users_are_sent_to_notice(app: Application) -> laravel::Result<()> {
    let user = User::factory().unverified().create().await?;

    app.get("/monitors")
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(email_verifications::show)?);

    Ok(())
}

#[laravel::test]
async fn verification_link_marks_email_verified(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email").acting_as(&user).await.assert_redirect();

    let emails = mail.queued::<VerificationEmail>();
    let link = &emails[0].mailable().url;

    app.get(link)
        .acting_as(&user)
        .await
        .assert_redirect_to(route!(monitors::index)?);

    let user = User::find_or_fail(user.id).await?;
    assert!(user.email_verified_at.is_some());

    Ok(())
}

#[laravel::test]
async fn verification_link_can_be_resent(app: Application) -> laravel::Result<()> {
    let mail = mail::fake();
    let user = User::factory().unverified().create().await?;

    app.post("/verify-email")
        .acting_as(&user)
        .from(&route!(email_verifications::show)?)
        .await
        .assert_redirect_back();

    mail.assert_queued_times::<VerificationEmail>(1);

    Ok(())
}
