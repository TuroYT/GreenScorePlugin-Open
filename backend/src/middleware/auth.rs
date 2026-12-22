use crate::dto::user_full::UserFull;
use crate::error::AppError;
use crate::service::auth_service::AuthService;
use axum::extract::FromRef;
use axum::http::request::Parts;
use axum::{
    extract::FromRequestParts, extract::Request, http::StatusCode, middleware::Next,
    response::Response,
};
use sqlx::MySqlPool;
use tower_sessions::Session;

/// Utilisateur connecté.
///
/// L'identité vient de la session. Les organisations, le statut administrateur et le service
/// sont relus en base à chaque requête : un retrait ou un changement de rôle s'applique tout de
/// suite, même si la session date d'avant.
pub struct AuthenticatedUser(pub UserFull);

impl<S> FromRequestParts<S> for AuthenticatedUser
where
    S: Send + Sync,
    MySqlPool: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let session = parts
            .extensions
            .get::<Session>()
            .ok_or(AppError::InternalServerError(
                "Session extension missing".to_string(),
            ))?;

        let user_full: UserFull = session
            .get("user_full")
            .await
            .map_err(|_| AppError::InternalServerError("Session error".to_string()))?
            .ok_or(AppError::AuthError(
                "errors.auth.unauthenticated".to_string(),
            ))?;

        let pool = MySqlPool::from_ref(state);
        let user_full =
            AuthService::refresh_access(&pool, user_full)
                .await?
                .ok_or(AppError::AuthError(
                    "errors.auth.unauthenticated".to_string(),
                ))?;

        Ok(AuthenticatedUser(user_full))
    }
}

pub async fn require_login_middleware(
    request: Request,
    next: Next,
) -> Result<Response, (StatusCode, axum::Json<serde_json::Value>)> {
    let session = request.extensions().get::<Session>().ok_or((
        StatusCode::INTERNAL_SERVER_ERROR,
        axum::Json(serde_json::json!({
            "success": false,
            "message": "Session extension missing",
        })),
    ))?;

    let user: Option<UserFull> = session.get("user_full").await.map_err(|_| {
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            axum::Json(serde_json::json!({
                "success": false,
                "message": "Session error",
            })),
        )
    })?;

    if user.is_some() {
        Ok(next.run(request).await)
    } else {
        Err((
            StatusCode::UNAUTHORIZED,
            axum::Json(serde_json::json!({
                "success": false,
                "message": "errors.auth.unauthenticated",
            })),
        ))
    }
}
