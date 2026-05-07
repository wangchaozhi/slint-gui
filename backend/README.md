# Backend

Axum + SeaORM + SQLite backend for the Slint desktop login demo.

## Quick start

1. Copy `.env.example` to `.env` if you want custom settings.
2. Run `cargo run` inside `backend/`.
3. Login from the Slint app with:
   - username: `admin`
   - password: `123456`

## API

- `GET /api/health`
- `POST /api/auth/login`
- `GET /api/auth/me`
- `POST /api/auth/logout`
- `GET /api/users`
- `POST /api/users`
- `POST /api/users/{user_id}/roles`
- `GET /api/roles`
- `POST /api/roles`
- `POST /api/roles/{role_id}/menus`
- `GET /api/menus`
- `POST /api/menus`

## Default RBAC seed

- role: `admin`
- menus: `dashboard`, `users`, `roles`, `menus`
