use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, game_sessions, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);

    route.get("/api/auth/csrf-token", auth::csrf_token);
    route.get("/api/auth/me", auth::show);
    route
        .post("/api/auth/register", auth::register)
        .middleware(Throttle::per_minute(5).bucket("registration"));
    route
        .post("/api/auth/login", auth::login)
        .middleware(Throttle::per_minute(5).bucket("login"));
    route.post("/api/auth/logout", auth::logout);
    route
        .post("/api/auth/verification-notifications", auth::resend)
        .middleware(Throttle::per_minute(6).bucket("verification-resend"));
    route
        .get("/api/auth/verify/{id}/{hash}", auth::verify)
        .middleware(Throttle::per_minute(6).bucket("verification-verify"));

    route.get("/api/games", game_sessions::show);
    route.post("/api/games", game_sessions::store);
    route.fallback(async || laravel::abort(404));
}
