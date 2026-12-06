use laravel::auth::{EmailVerification, MustVerifyEmail};
use laravel::prelude::*;

use crate::http::handlers::monitors;
use crate::models::User;

pub async fn store(user: Authenticated<User>, verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if user.has_verified_email() {
        return Ok(Redirect::intended(monitors::index, ()));
    }

    verification.send_link(&user).await?;

    Ok(Redirect::back().with("status", "Un nouveau lien de vérification vient de vous être envoyé."))
}
