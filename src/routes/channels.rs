use laravel::broadcast::Channels;
use laravel::prelude::*;

use crate::models::{Monitor, User};

pub fn routes(channel: &mut Channels) {
    channel.private("users.{user_id}.monitors", user_monitors);
    channel.private("monitors.{monitor}", monitor);
}

async fn user_monitors(Params(user_id): Params<u64>, user: Authenticated<User>) -> bool {
    user.id == user_id
}

async fn monitor(monitor: Monitor, user: Authenticated<User>) -> bool {
    monitor.user_id == user.id
}
