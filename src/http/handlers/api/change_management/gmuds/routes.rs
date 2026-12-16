use laravel::prelude::*;

use super::handlers;

/// Registered by `http::registry` inside the authenticated `/api` group.
pub fn routes(route: &mut Router) {
    route.get("/gmuds", handlers::index);
    route.post("/gmuds", handlers::store);
    route.get("/gmuds/{gmud}", handlers::show);
    route.put("/gmuds/{gmud}", handlers::update);
    route.delete("/gmuds/{gmud}", handlers::destroy);
}
