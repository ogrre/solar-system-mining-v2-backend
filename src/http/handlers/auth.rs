use laravel::auth::{Auth, Authenticated, EmailVerification, MustVerifyEmail};
use laravel::config::Section;
use laravel::hash::Password;
use laravel::http::{Created, StatusCode};
use laravel::model::create;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::config::frontend::Frontend;
use crate::events::AccountRegistered;
use crate::models::{Company, User};

#[laravel::input]
#[validate(anyone)]
pub struct Register {
    #[validate(required, max_length(100))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, max_length(80))]
    pub company_name: String,
    #[validate(required, password, confirmed)]
    pub password: Password,
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn csrf_token() -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "token": laravel::session::csrf_token()? })))
}

pub async fn register(
    auth: Auth<User>,
    verification: EmailVerification<User>,
    Valid(form): Valid<Register>,
) -> laravel::Result<Created<Value>> {
    let (user, company) = laravel::db::transaction(async |_| {
        let user = create!(User {
            name: &form.name,
            email: &form.email,
            password: &form.password,
        })
        .await?;

        let company = create!(Company {
            user_id: user.id,
            name: &form.company_name,
        })
        .await?;

        Ok((user, company))
    })
    .await?;

    let verification_url = verification.url(&user)?;
    auth.login(&user).await?;
    AccountRegistered {
        user_id: user.id,
        verification_url,
    }
    .dispatch()
    .await?;

    Ok(Created(json!({
        "user": user_payload(&user),
        "company": company_payload(&company),
        "email_verification_required": true,
    })))
}

pub async fn login(auth: Auth<User>, Valid(form): Valid<Login>) -> laravel::Result<Json<Value>> {
    let user = auth.attempt(&form.email, &form.password).await?;

    Ok(Json(json!({ "user": user_payload(&user) })))
}

pub async fn logout(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    auth.logout().await?;

    Ok(Json(json!({ "authenticated": false })))
}

pub async fn show(auth: Auth<User>) -> laravel::Result<Json<Value>> {
    let Some(user) = auth.user().await? else {
        return Ok(Json(json!({ "authenticated": false })));
    };

    let company = Company::first_where(Company::user_id.eq(user.id)).await?;

    Ok(Json(json!({
        "authenticated": true,
        "user": user_payload(&user),
        "company": company.as_ref().map(company_payload),
    })))
}

pub async fn resend(
    Authenticated(user): Authenticated<User>,
    verification: EmailVerification<User>,
) -> laravel::Result<Json<Value>> {
    if !user.has_verified_email() {
        verification.send_link(&user).await?;
    }

    Ok(Json(
        json!({ "email_verification_required": !user.has_verified_email() }),
    ))
}

#[laravel::auth::page(verify_email)]
pub async fn verify(verification: EmailVerification<User>, frontend: Section<Frontend>) -> laravel::Result<Redirect> {
    verification.verify().await?;

    Ok(Redirect::to(format!(
        "{}/?email_verified=1",
        frontend.url.trim_end_matches('/')
    )))
}

fn user_payload(user: &User) -> Value {
    json!({
        "id": user.id,
        "name": user.name,
        "email": user.email,
        "email_verified": user.has_verified_email(),
    })
}

fn company_payload(company: &Company) -> Value {
    json!({ "id": company.id, "name": company.name })
}

pub fn unavailable(status: StatusCode, message: &'static str) -> Response {
    (status, Json(json!({ "message": message }))).into_response()
}
