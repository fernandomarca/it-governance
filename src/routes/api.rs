use laravel::prelude::*;

use crate::http::handlers::api;
use crate::http::registry;

/// Sem token por enquanto: a autenticação virá de um Keycloak à parte.
pub fn routes(route: &mut Router) {
    route.get("/version", api::version::show);

    registry::api_routes(route);
}
