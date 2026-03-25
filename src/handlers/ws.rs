use axum::{
    extract::{
        Query, State,
        ws::{Message, WebSocket, WebSocketUpgrade},
    },
    response::Response,
};
use futures::{sink::SinkExt, stream::StreamExt};
use jsonwebtoken::{DecodingKey, Validation, decode};
use serde::Deserialize;
use std::sync::Arc;
use tokio::sync::broadcast;
use uuid::Uuid;

use crate::{
    AppState,
    handlers::auth::Claims,
    models::{
        message::{ChatMessage, ClientMessage},
        user,
    },
};

#[derive(Deserialize)]
pub struct WsQuery {
    token: String,
}

pub async fn ws_handler(
    ws: WebSocketUpgrade,
    Query(query): Query<WsQuery>,
    State(state): State<Arc<AppState>>,
) -> Response {
    let claims = decode::<Claims>(
        &query.token,
        &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
        &Validation::default(),
    );

    match claims {
        Ok(data) => ws.on_upgrade(move |socket| handle_socket(socket, data.claims, state)),
        Err(_) => axum::response::Response::builder()
            .status(401)
            .body(axum::body::Body::from("unauthorized"))
            .unwrap(),
    }
}

pub async fn handle_socket(socket: WebSocket, claims: Claims, state: Arc<AppState>) {
    let (mut sender, mut receiver) = socket.split();

    let user_id = claims.sub;
    let username = claims.username.clone();

    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<ChatMessage>();

    let mut send_task = tokio::spawn(async move {
        while let Some(msg) = rx.recv().await {
            let json = serde_json::to_string(&msg).unwrap();
            if sender.send(Message::Text(json.into())).await.is_err() {
                break;
            }
        }
    });

    let state_clone = state.clone();
    let tx_clone = tx.clone();
    let username_clone = username.clone();

    let mut recv_task = tokio::spawn(async move {
        while let Some(Ok(Message::Text(text))) = receiver.next().await {
            let parsed = serde_json::from_str::<ClientMessage>(&text);

            match parsed {
                Ok(ClientMessage::RoomMessage { room_id, content }) => {
                    handle_room_message(
                        &state_clone,
                        user_id,
                        &username_clone,
                        room_id,
                        content,
                        &tx_clone,
                    )
                    .await
                }
                Ok(ClientMessage::DirectMessage {
                    recipient_id,
                    content,
                }) => {
                    handle_direct_message(
                        &state_clone,
                        user_id,
                        &username_clone,
                        recipient_id,
                        content,
                        &tx_clone,
                    )
                    .await;
                }
                Err(_) => {
                    tracing::warn!("received invalid message from {}", user_id)
                }
            }
        }
    });

    subscribe_to_dm_channel(&state, user_id, tx.clone()).await;

    tokio::select! {
        _ = &mut send_task => recv_task.abort(),
        _ = &mut recv_task => send_task.abort(),
    }

    tracing::info!("user {} disconnected", user_id)
}

async fn handle_room_message(
    state: &Arc<AppState>,
    sender_id: Uuid,
    sender_username: &str,
    room_id: Uuid,
    content: String,
    tx: &tokio::sync::mpsc::UnboundedSender<ChatMessage>,
) {
    let row = sqlx::query!(
        r#"
        INSERT INTO room_messages (room_id, sender_id, content)
        VALUES ($1, $2, $3)
        RETURNING id, created_at
        "#,
        room_id,
        sender_id,
        content
    )
    .fetch_one(&state.db)
    .await;

    let row = match row {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("failed to persist room message: {}", e);
            return;
        }
    };

    let msg = ChatMessage::RoomMessage {
        id: row.id,
        room_id,
        sender_id,
        sender_username: sender_username.to_string(),
        content,
        created_at: row.created_at,
    };

    let broadcast_tx = get_or_create_room_channel(state, room_id).await;

    let _ = broadcast_tx.send(msg.clone());

    let _ = tx.send(msg);
}

async fn handle_direct_message(
    state: &Arc<AppState>,
    sender_id: Uuid,
    sender_username: &str,
    recipient_id: Uuid,
    content: String,
    tx: &tokio::sync::mpsc::UnboundedSender<ChatMessage>,
) {
    let row = sqlx::query!(
        r#"
        INSERT INTO direct_messages (sender_id, recipient_id, content)
        VALUES ($1, $2, $3)
        RETURNING id, created_at
        "#,
        sender_id,
        recipient_id,
        content
    )
    .fetch_one(&state.db)
    .await;

    let row = match row {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("failed to persist DM: {}", e);
            return;
        }
    };

    let msg = ChatMessage::DirectMessage {
        id: row.id,
        sender_id,
        sender_username: sender_username.to_string(),
        recipient_id,
        content,
        created_at: row.created_at,
    };

    let broadcast_tx = get_or_create_dm_channel(state, sender_id, recipient_id).await;

    let _ = broadcast_tx.send(msg.clone());

    let _ = tx.send(msg);
}

async fn get_or_create_room_channel(
    state: &Arc<AppState>,
    room_id: Uuid,
) -> broadcast::Sender<ChatMessage> {
    {
        let channels = state.room_channels.read().await;
        if let Some(tx) = channels.get(&room_id) {
            return tx.clone();
        }
    }

    let mut channels = state.room_channels.write().await;
    channels
        .entry(room_id)
        .or_insert_with(|| broadcast::channel(100).0)
        .clone()
}

async fn get_or_create_dm_channel(
    state: &Arc<AppState>,
    user_a: Uuid,
    user_b: Uuid,
) -> broadcast::Sender<ChatMessage> {
    let key = if user_a < user_b {
        (user_a, user_b)
    } else {
        (user_b, user_a)
    };

    {
        let channels = state.dm_channels.read().await;
        if let Some(tx) = channels.get(&key) {
            return tx.clone();
        }
    }

    let mut channels = state.dm_channels.write().await;
    channels
        .entry(key)
        .or_insert_with(|| broadcast::channel(100).0)
        .clone()
}

async fn subscribe_to_dm_channel(
    state: &Arc<AppState>,
    user_id: Uuid,
    tx: tokio::sync::mpsc::UnboundedSender<ChatMessage>,
) {
    let channels = state.dm_channels.read().await;
    for ((user_a, user_b), broadcast_tx) in channels.iter() {
        if *user_a == user_id || *user_b == user_id {
            let mut rx = broadcast_tx.subscribe();
            let tx_clone = tx.clone();
            tokio::spawn(async move {
                while let Ok(msg) = rx.recv().await {
                    if tx_clone.send(msg).is_err() {
                        break;
                    }
                }
            });
        }
    }
}
