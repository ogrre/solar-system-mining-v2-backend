use laravel::auth::{Authenticated, MustVerifyEmail};
use laravel::http::{Created, StatusCode};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::http::handlers::auth;
use crate::models::{Company, GameSession, User};

pub async fn show(Authenticated(user): Authenticated<User>) -> laravel::Result<Json<Value>> {
    let company = Company::first_where(Company::user_id.eq(user.id)).await?;
    let game = match &company {
        Some(company) => GameSession::first_where(GameSession::company_id.eq(company.id)).await?,
        None => None,
    };

    Ok(Json(json!({
        "company": company.as_ref().map(|company| json!({ "id": company.id, "name": company.name })),
        "game": game.as_ref().map(game_payload),
    })))
}

pub async fn store(Authenticated(user): Authenticated<User>) -> laravel::Result<Response> {
    if !user.has_verified_email() {
        return Ok(auth::unavailable(
            StatusCode::FORBIDDEN,
            "Verify your email address before starting a game.",
        ));
    }

    let Some(company) = Company::first_where(Company::user_id.eq(user.id)).await? else {
        return Ok(auth::unavailable(StatusCode::CONFLICT, "Create a company first."));
    };

    if let Some(game) = GameSession::first_where(GameSession::company_id.eq(company.id)).await? {
        return Ok(Json(json!({ "game": game_payload(&game) })).into_response());
    }

    let game = create!(GameSession {
        company_id: company.id,
        status: "active",
        started_at: laravel::now(),
    })
    .await?;

    Ok(Created(json!({ "game": game_payload(&game) })).into_response())
}

fn game_payload(game: &GameSession) -> Value {
    json!({
        "id": game.id,
        "status": game.status,
        "started_at": game.started_at,
    })
}
