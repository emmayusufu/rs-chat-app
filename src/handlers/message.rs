use axum::{
    Json,
    extract::{Path, State},
};
use std::sync::Arc;
use uuid::Uuid;

use crate::{AppState, errors::AppError, extractors::AuthUser, models::message::DirectMessageRow};

pub async fn dm_history(
    State(state): State<Arc<AppState>>,
    auth: AuthUser,
    Path(other_user_id): Path<Uuid>,
) -> Result<Json<Vec<DirectMessageRow>>, AppError> {
    let messages = sqlx::query_as!(
        DirectMessageRow,
        r#"
        SELECT
            dm.id as "id!",
            dm.sender_id as "sender_id!",
            u.username as "sender_username!",
            dm.recipient_id as "recipient_id!",
            dm.content as "content!",
            dm.created_at as "created_at!"
        FROM direct_messages dm
        JOIN users u ON u.id = dm.sender_id
        WHERE
            (dm.sender_id = $1 AND dm.recipient_id = $2)
            OR
            (dm.sender_id = $2 AND dm.recipient_id = $1)
        ORDER BY dm.created_at ASC
        LIMIT 50
        "#,
        auth.user_id,
        other_user_id,
    )
    .fetch_all(&state.db)
    .await?;

    Ok(Json(messages))
}
