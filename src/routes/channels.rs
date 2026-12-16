use infrastructure::identity::UserModel;
use laravel::broadcast::Channels;
use laravel::prelude::*;

/// The channels, as the handler of `POST /api/broadcasting/auth`: clients outside the browser
/// authorize their subscriptions with their API token there.
pub fn authorizations() -> Channels {
    let mut channels = Channels::default();
    routes(&mut channels);
    channels
}

pub fn routes(channel: &mut Channels) {
    channel.private("users", async |_user: Authenticated<UserModel>| true);
}
