use laravel::auth::Auth;
use laravel::prelude::*;

use crate::http::handlers::{monitors, sessions};
use crate::models::User;

pub async fn show(auth: Auth<User>) -> laravel::Result<Redirect> {
    if auth.check().await? {
        return Ok(redirect!(monitors::index));
    }

    Ok(redirect!(sessions::create))
}
