use laravel::http::Method;
use laravel::http::client;
use laravel::mail::{self, Address, Message};
use laravel::testing::prelude::*;

#[laravel::test]
async fn mailpit_mailer_posts_the_email_to_mailpit(_app: Application) -> laravel::Result<()> {
    let http = client::fake().with("*/api/v1/send", json!({ "ID": "abc123" }));

    mail::mailer("mailpit")
        .to(Address::new("ada@example.com").with_name("Ada"))
        .send(
            Message::new()
                .subject("Bonjour")
                .text("Salut Ada")
                .html("<p>Salut Ada</p>"),
        )
        .await?;

    http.assert_sent(|request| {
        let data = request.data();

        request.method() == Method::POST
            && request.url() == "http://127.0.0.1:8026/api/v1/send"
            && data["Subject"] == "Bonjour"
            && data["To"][0]["Email"] == "ada@example.com"
            && data["To"][0]["Name"] == "Ada"
            && data["Text"] == "Salut Ada"
            && data["HTML"] == "<p>Salut Ada</p>"
            && data["From"]["Email"].as_str().is_some_and(|email| !email.is_empty())
    });

    Ok(())
}
