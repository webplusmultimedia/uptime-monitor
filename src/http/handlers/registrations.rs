use laravel::auth::{Auth, EmailVerification};
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::config::services::Registration;
use crate::http::handlers::monitors;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewRegistration {
    #[validate(required, max_length(255))]
    name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    email: String,
    #[validate(required, min_length(8), confirmed)]
    password: Password,
}

pub async fn create(registration: Section<Registration>) -> laravel::Result<Page> {
    ensure_open(&registration)?;

    Ok(inertia::render("auth/Register", props! {}))
}

pub async fn store(
    registration: Section<Registration>,
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<NewRegistration>,
) -> laravel::Result<Redirect> {
    ensure_open(&registration)?;

    let user = create!(User {
        name: &form.name,
        email: &form.email,
        password: &form.password,
    })
    .await?;

    auth.login(&user).await?;

    verification.send_link(&user).await?;

    Ok(redirect!(monitors::index))
}

fn ensure_open(registration: &Registration) -> laravel::Result<()> {
    if registration.open {
        Ok(())
    } else {
        Err(laravel::abort(404))
    }
}
