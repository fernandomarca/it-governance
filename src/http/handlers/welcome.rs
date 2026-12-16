use laravel::prelude::*;

use crate::http::handlers::web::change_management::gmuds::handlers as gmuds;

/// The app is the GMUD register: its home is the list.
pub async fn show() -> Redirect {
    redirect!(gmuds::index)
}
