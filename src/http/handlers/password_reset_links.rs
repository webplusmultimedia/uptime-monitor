use laravel::auth::Passwords;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewResetLink {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
}

pub async fn create() -> Page {
    inertia::render("auth/ForgotPassword", props! {})
}

pub async fn store(passwords: Passwords<User>, Valid(form): Valid<NewResetLink>) -> laravel::Result<Redirect> {
    passwords.send_reset_link(&form.email).await?;

    Ok(Redirect::back().with(
        "status",
        "Si un compte existe pour cette adresse, un lien vient d'y être envoyé.",
    ))
}
