use laravel::prelude::*;

use crate::http::handlers::web::change_management::gmuds::handlers as gmuds;
use crate::http::registry;
use crate::routes::docs;

/// Sem login por enquanto: a autenticação virá de um Keycloak à parte. Até lá, todos usam o
/// ator anônimo (`http::actor::anonymous`).
pub fn routes(route: &mut Router) {
    route.get("/", async || redirect!(gmuds::index));

    registry::web_routes(route);
    docs::routes(route);

    route.fallback(async || laravel::abort(404));
}
