use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ClientMessage {
    RoomMessage { room_id: Uuid, content: String },
    DirectMessage { recipient_id: Uuid, content: String },
}

#[derive(Debug, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ChatMessage {
    RoomMessage {
        id: Uuid,
        room_id: Uuid,
        sender_id: Uuid,
        sender_username: String,
        content: String,
        created_at: DateTime<Utc>,
    },
    DirectMessage {
        id: Uuid,
        sender_id: Uuid,
        sender_username: String,
        recipient_id: Uuid,
        content: String,
        created_at: DateTime<Utc>,
    },
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct RoomMessageRow {
    pub id: Uuid,
    pub room_id: Uuid,
    pub sender_id: Uuid,
    pub sender_username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct DirectMessageRow {
    pub id: Uuid,
    pub recipient_id: Uuid,
    pub sender_id: Uuid,
    pub sender_username: String,
    pub content: String,
    pub created_at: DateTime<Utc>,
}
