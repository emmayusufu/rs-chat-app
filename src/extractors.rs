use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, request::Parts},
};

use crate::handlers::auth::Claims;
use jsonwebtoken::{DecodingKey, Validation, decode};
use uuid::Uuid;

pub struct AuthUser {
    pub user_id: Uuid,
    pub user_name: String,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = (StatusCode, &'static str);

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let token = extract_bearer_token(&parts.headers).ok_or((
            StatusCode::INTERNAL_SERVER_ERROR,
            "missing or invalid authorization",
        ))?;

        let secret = parts
            .extensions
            .get::<String>()
            .ok_or((StatusCode::INTERNAL_SERVER_ERROR, "missing jwt secret"))?;

        let claims = decode::<Claims>(
            token,
            &DecodingKey::from_secret(secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| (StatusCode::UNAUTHORIZED, "invalid or expired token"))?
        .claims;

        Ok(AuthUser {
            user_id: claims.sub,
            user_name: claims.username,
        })
    }
}

fn extract_bearer_token(headers: &HeaderMap) -> Option<&str> {
    let header = headers.get("Authorization")?.to_str().ok()?;
    header.strip_prefix("Bearer ")
}
