use laravel::auth::{Authenticate, RedirectIfAuthenticated, RequireVerifiedEmail};
use laravel::http::middleware::{PreventRequestForgery, Throttle};
use laravel::prelude::*;
use laravel::routing::resource;

use crate::http::handlers::{
    email_verifications, home, monitor_pauses, monitors, password_reset_links, password_resets, registrations,
    sessions, verification_resends,
};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/register", registrations::create);
        route.post("/register", registrations::store);
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
        route.get("/forgot-password", password_reset_links::create);
        route.post("/forgot-password", password_reset_links::store);
        route.get("/reset-password/{token}", password_resets::create);
        route.post("/reset-password", password_resets::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);
        route.get("/verify-email", email_verifications::show);
        route
            .post("/verify-email", verification_resends::store)
            .middleware(Throttle::per_minute(6).bucket("verification-resend"));
        route
            .get("/verify-email/{id}/{hash}", email_verifications::store)
            .middleware(Throttle::per_minute(6).bucket("verification-verify"));
    });

    route
        .middleware(Authenticate)
        .middleware(RequireVerifiedEmail)
        .group(|route| {
            resource!(monitors);
            route.post("/monitors/{monitor}/pause", monitor_pauses::store);
            route.delete("/monitors/{monitor}/pause", monitor_pauses::destroy);
        });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
