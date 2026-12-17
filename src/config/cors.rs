use laravel::config;
use laravel::config::Env;
use laravel::config::cors::{Allowed, Cors};
use laravel::time::ToSpan;

#[config::section]
fn cors(env: &Env) -> Cors {
    let origins = env
        .get("FRONTEND_ORIGINS")
        .unwrap_or_else(|| "http://localhost:5173".to_owned())
        .split(',')
        .map(str::trim)
        .filter(|origin| !origin.is_empty())
        .map(str::to_owned)
        .collect::<Vec<_>>();

    Cors {
        paths: vec!["api/*".to_owned()],
        methods: Allowed::Any,
        origins: Allowed::only(origins),
        origin_patterns: Vec::new(),
        headers: Allowed::Any,
        exposed_headers: Vec::new(),
        max_age: Some(0.seconds().into()),
        credentials: true,
    }
}
