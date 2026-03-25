# rs_chat_app

Real-time chat backend in Rust. JWT auth, rooms, direct messages, WebSocket broadcasting, message history — all persisted in Postgres.

## Stack

- [Axum](https://github.com/tokio-rs/axum) — HTTP + WebSocket
- [SQLx](https://github.com/launchbadge/sqlx) — async Postgres with compile-time query checking
- JWT (HS256, 7-day expiry) + bcrypt
- Docker Compose for local Postgres

## Setup

```bash
docker compose up -d
cp .env.example .env
sqlx migrate run
cargo run
```

**Prerequisites:** Rust, Docker, `sqlx-cli`

```bash
cargo install sqlx-cli --no-default-features --features postgres
```

**Env vars:**

| Variable | Description |
|---|---|
| `DATABASE_URL` | Postgres connection string |
| `JWT_SECRET` | JWT signing key |
| `SQLX_OFFLINE` | Set to `true` to build without a live DB connection |

## API

All routes except `/auth/*` require `Authorization: Bearer <token>`.

### Auth

```
POST /auth/register   { username, email, password }
POST /auth/login      { email, password }
```

Both return `{ token, user_id, username }`.

### Users

```
GET /users
```

### Rooms

```
POST /rooms                    { name }         — create a room
GET  /rooms                    — list all rooms
POST /rooms/:id/join           — join a room
GET  /rooms/:id/members        — list members
GET  /rooms/:id/messages       — message history (last 50)
```

### Direct messages

```
GET /dm/:user_id/messages      — conversation history with a user (last 50)
```

### WebSocket

```
GET /ws?token=<jwt>
```

Connect with a valid JWT. Send JSON messages:

```json
{ "type": "room_message", "room_id": "<uuid>", "content": "hey" }
{ "type": "direct_message", "recipient_id": "<uuid>", "content": "hey" }
```

Incoming messages are broadcast to everyone in the room (or the DM pair) and persisted to the database.

## Project structure

```
src/
├── main.rs
├── db.rs
├── errors.rs
├── extractors.rs
├── handlers/
│   ├── auth.rs
│   ├── message.rs
│   ├── rooms.rs
│   └── ws.rs
└── models/
    ├── message.rs
    ├── room.rs
    └── user.rs
migrations/
├── *_init.sql
├── *_create_rooms.sql
└── *_create_messages.sql
```

## License

MIT
