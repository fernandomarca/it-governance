use laravel::prelude::*;

use super::handlers;

/// Registradas por `http::registry` fora do grupo com login, enquanto o app não tem autenticação.
pub fn routes(route: &mut Router) {
    route.get("/gmuds/{gmud}/decision", handlers::edit);
    route.put("/gmuds/{gmud}/decision", handlers::update);
}
