use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::prelude::*;

use crate::http::handlers::{sessions, users, welcome};
use crate::http::registry;
use crate::routes::docs;

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    // The GMUD pages need no sign-in yet; move this back into the `Authenticate` group with it.
    registry::web_routes(route);

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", sessions::create);
        route.post("/login", sessions::store);
    });

    route.middleware(Authenticate).group(|route| {
        route.post("/logout", sessions::destroy);

        route.get("/users", users::index);
        route.get("/users/create", users::create);
        route.post("/users", users::store);
        route.get("/users/{user}/edit", users::edit);
        route.put("/users/{user}", users::update);
        route.delete("/users/{user}", users::destroy);

        docs::routes(route);
    });

    route.fallback(async || laravel::abort(404));
}
