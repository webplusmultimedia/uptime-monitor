use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::User;

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user_id}.monitors", user_monitors);
}

async fn user_monitors(Params(user_id): Params<u64>, user: Authenticated<User>) -> bool {
    user.id == user_id
}
