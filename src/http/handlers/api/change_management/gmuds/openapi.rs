use application::change_management::GmudOutput;

use super::handlers;

/// Merged by `http::registry` into `openapi::document()`.
#[derive(utoipa::OpenApi)]
#[openapi(
    paths(handlers::index, handlers::store, handlers::show, handlers::update, handlers::destroy),
    components(schemas(GmudOutput)),
    tags((name = "gmuds", description = "Creating, listing, showing, updating and deleting gmuds (change_management context)"))
)]
pub struct Api;
