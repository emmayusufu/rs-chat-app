use axum::{Json, extract::State};
use chrono::{DateTime, Utc};
use serde::Serialize;
use std::sync::Arc;
use uuid::Uuid;

use crate::{
    AppState,
    errors::AppError,
    extractors::AuthUser,
    models::room::{CreateRoomRequest, Room},
};

pub async fn create_room(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Json(payload): Json<CreateRoomRequest>,
) -> Result<Json<Room>, AppError> {
    let room = sqlx::query_as!(
        Room,
        r#"
        INSERT INTO rooms (name, created_by)
        VALUES ($1, $2)
        RETURNING id, name, created_by, created_at
        "#,
        payload.name,
        auth.user_id
    )
    .fetch_one(&state.db)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.constraint().is_some() => {
            AppError::BadRequest("room name is alrady taken".into())
        }
        _ => AppError::Db(e),
    })?;

    sqlx::query!(
        "INSERT INTO room_members (room_id, user_id) VALUES($1, $2)",
        room.id,
        auth.user_id
    )
    .execute(&state.db)
    .await?;

    Ok(Json(room))
}

pub async fn list_rooms(
    State(state): State<Arc<AppState>>,
    _auth_user: AuthUser,
) -> Result<Json<Vec<Room>>, AppError> {
    let rooms = sqlx::query_as!(
        Room,
        "SELECT id, name, created_at, created_by FROM rooms ORDER BY created_at DESC"
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(rooms))
}

pub async fn join_room(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    axum::extract::Path(room_id): axum::extract::Path<Uuid>,
) -> Result<Json<serde_json::Value>, AppError> {
    let exists = sqlx::query!("SELECT id FROM rooms WHERE id = $1", room_id)
        .fetch_optional(&state.db)
        .await?;

    if exists.is_none() {
        return Err(AppError::BadRequest("room not found".into()));
    }

    sqlx::query!(
        r#"
        INSERT INTO room_members (room_id, user_id)
        VALUES($1,$2)
        ON CONFLICT DO NOTHING
        "#,
        room_id,
        auth.user_id
    )
    .execute(&state.db)
    .await?;

    Ok(Json(serde_json::json!({ "message": "joined room"})))
}

#[derive(Serialize, sqlx::FromRow)]
pub struct RoomMember {
    pub user_id: Uuid,
    pub username: String,
    pub joined_at: DateTime<Utc>,
}

pub async fn list_room_members(
    State(state): State<Arc<AppState>>,
    _auth: AuthUser,
    axum::extract::Path(room_id): axum::extract::Path<Uuid>,
) -> Result<Json<Vec<RoomMember>>, AppError> {
    let members = sqlx::query_as!(
        RoomMember,
        r#"
        SELECT u.id as user_id, u.username, rm.joined_at
        FROM room_members rm
        JOIN users u ON u.id = rm.user_id
        WHERE rm.room_id = $1
        ORDER BY rm.joined_at ASC
        "#,
        room_id
    )
    .fetch_all(&state.db)
    .await?;
    Ok(Json(members))
}

use crate::models::message::RoomMessageRow;

pub async fn room_message_history(
    State(state): State<Arc<AppState>>,
    _auth: AuthUser,
    axum::extract::Path(room_id): axum::extract::Path<Uuid>,
) -> Result<Json<Vec<RoomMessageRow>>, AppError> {
    let messages = sqlx::query_as!(
        RoomMessageRow,
        r#"
        SELECT
            rm.id,
            rm.room_id,
            rm.sender_id,
            u.username as sender_username,
            rm.content,
            rm.created_at
        FROM room_messages rm
        JOIN users u ON u.id = rm.sender_id
        WHERE rm.room_id = $1
        ORDER BY rm.created_at ASC
        LIMIT 50
        "#,
        room_id
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(messages))
}
