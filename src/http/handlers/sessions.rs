use laravel::auth::Auth;
use laravel::config::Section;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::config::services::Registration;
use crate::http::handlers::monitors;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct NewSession {
    #[transform(lowercase)]
    #[validate(required, email)]
    email: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::auth::page(login)]
pub async fn create(registration: Section<Registration>) -> Page {
    inertia::render("auth/Login", props! { can_register => registration.open })
}

pub async fn store(auth: Auth<User>, login: ValidRequest<NewSession>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let key = format!("login:{}|{}", login.email, login.request().ip());

    if let Err(throttled) = rate_limit::check(&key, limit).await? {
        let seconds = throttled.retry_after().as_secs().max(1);
        invalid!(email => format!("Trop de tentatives. Réessayez dans {seconds} secondes."));
    }

    if let Err(error) = auth
        .attempt(&login.email, &login.password)
        .remember(login.remember)
        .await
    {
        rate_limit::hit(&key, limit).await?;
        return Err(error);
    }

    rate_limit::clear(&key).await?;

    Ok(Redirect::intended(monitors::index, ()))
}

pub async fn destroy(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;

    inertia.clear_history();

    Ok(redirect!(create))
}
