# rs_chat_app

A chat application backend built with Rust. Handles user authentication (register/login) with JWT tokens and bcrypt password hashing, backed by PostgreSQL.

Work in progress — chat functionality (WebSockets, messaging) is next.

## Stack

- **Axum** — HTTP framework
- **SQLx** — async Postgres driver with compile-time query checking
- **JWT** — stateless auth tokens (7-day expiry)
- **bcrypt** — password hashing
- **Docker Compose** — local Postgres instance

## Getting started

### Prerequisites

- Rust (edition 2024)
- Docker & Docker Compose
- sqlx-cli (`cargo install sqlx-cli --no-default-features --features postgres`)

### Setup

```bash
# start postgres
docker compose up -d

# copy env and adjust if needed
cp .env.example .env

# run migrations
sqlx migrate run

# run the server
cargo run
```

### Environment variables

| Variable       | Description              |
|----------------|--------------------------|
| `DATABASE_URL` | Postgres connection string |
| `JWT_SECRET`   | Signing key for JWT tokens |

See `.env.example` for defaults.

## API

### `POST /register`

```json
{
  "username": "emma",
  "email": "emma@example.com",
  "password": "secret"
}
```

Returns `{ "token": "...", "user_id": "...", "username": "emma" }`

### `POST /login`

```json
{
  "email": "emma@example.com",
  "password": "secret"
}
```

Returns the same shape as register.

## Project structure

```
src/
├── main.rs            # entry point, app state
├── db.rs              # connection pool setup
├── errors.rs          # error types → HTTP responses
├── handlers/
│   └── auth.rs        # register + login endpoints
└── models/
    └── user.rs        # request/response structs
migrations/
└── 001_init.sql       # users table
```

## License

MIT
