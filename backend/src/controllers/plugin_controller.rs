use crate::dto::save_monitored_website_request_dto::SaveMonitoredWebsiteRequest;
use crate::dto::user_full::UserFull;
use crate::error::AppError;
use crate::middleware::auth::AuthenticatedUser;
use crate::service::equivalent_service::EquivalentService;
use crate::service::monitored_website_service::MonitoredWebsiteService;
use axum::Json;
use axum::extract::State;
use serde_json::{Value, json};
use sqlx::MySqlPool;
use tower_sessions::Session;

pub async fn get_equivalent(
    session: Session,
    State(pool): State<MySqlPool>,
    Json(payload): Json<Value>,
) -> Result<Json<Value>, AppError> {
    let gco2 = payload.get("gCO2").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let count = payload
        .get("count")
        .and_then(|v| v.as_u64())
        .map(|v| v as i32)
        .unwrap_or(3);

    if gco2 <= 0.0 {
        return Err(AppError::BadRequest(
            "Invalid or missing gCO2 parameter".to_string(),
        ));
    }

    let user_id: Option<i64> = session
        .get("user_full")
        .await
        .map_err(|_| AppError::InternalServerError("Session error".to_string()))?
        .map(|user_full: UserFull| user_full.user.id);

    let equivalents = EquivalentService::equivalent(&pool, user_id, count, gco2)
        .await
        .map_err(AppError::from)?;

    Ok(Json(json!({
        "success": true,
        "data": equivalents
    })))
}

pub async fn save_monitored_website_data(
    session: Session,
    State(pool): State<MySqlPool>,
    AuthenticatedUser(mut user_full): AuthenticatedUser,
    Json(payload): Json<SaveMonitoredWebsiteRequest>,
) -> Result<Json<Value>, AppError> {
    let monitored_website = payload.into_monitored_website(user_full.user.id);

    let total = MonitoredWebsiteService::save_monitored_website_data(&pool, &monitored_website)
        .await?
        .unwrap_or(user_full.user.total_carbon_footprint + monitored_website.carbon_footprint);

    user_full.user.total_carbon_footprint = total;

    session
        .insert("user_full", user_full)
        .await
        .map_err(|_| AppError::InternalServerError("Session error".to_string()))?;

    Ok(Json(json!({
        "success": true,
        "total_carbon_footprint": total
    })))
}
