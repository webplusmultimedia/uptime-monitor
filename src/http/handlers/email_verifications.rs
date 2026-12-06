use laravel::auth::{EmailVerification, InvalidVerificationLink, MustVerifyEmail};
use laravel::inertia::{self, props};
use laravel::prelude::*;
use laravel::url::InvalidSignature;

use crate::http::handlers::monitors;
use crate::models::User;

#[laravel::auth::page(verification_notice)]
pub async fn show(user: Authenticated<User>) -> Response {
    if user.has_verified_email() {
        return Redirect::intended(monitors::index, ()).into_response();
    }

    inertia::render("auth/VerifyEmail", props! { "email" => &user.email }).into_response()
}

#[laravel::auth::page(verify_email)]
pub async fn store(verification: EmailVerification<User>) -> laravel::Result<Redirect> {
    if let Err(error) = verification.verify().await {
        if error.is::<InvalidSignature>() || error.is::<InvalidVerificationLink>() {
            return Ok(redirect!(show).with(
                "status",
                "Ce lien de vérification a expiré ou n'est pas valide. Demandez-en un nouveau.",
            ));
        }

        return Err(error);
    }

    Ok(Redirect::intended(monitors::index, ()).with("status", "Votre adresse email est vérifiée."))
}
