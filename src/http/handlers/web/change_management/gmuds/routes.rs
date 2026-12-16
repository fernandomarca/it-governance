use laravel::prelude::*;

use super::handlers;

/// Registradas por `http::registry` fora do grupo com login, enquanto o app não tem autenticação.
pub fn routes(route: &mut Router) {
    route.get("/gmuds", handlers::index);
    route.get("/gmuds/create", handlers::create);
    route.post("/gmuds", handlers::store);
    route.get("/gmuds/{gmud}", handlers::show);
    route.get("/gmuds/{gmud}/edit", handlers::edit);
    route.put("/gmuds/{gmud}", handlers::update);
    route.delete("/gmuds/{gmud}", handlers::destroy);
}
