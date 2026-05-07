use anyhow::Context;
use axum::{routing::{get, post}, Router};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    config::AppConfig,
    db,
    handlers::{auth, health, rbac},
    services::{auth_service::AuthService, rbac_service::RbacService},
};

#[derive(Clone)]
pub struct AppState {
    pub auth_service: AuthService,
    pub rbac_service: RbacService,
}

pub async fn build(config: &AppConfig) -> anyhow::Result<Router> {
    let db = db::connect(config)
        .await
        .context("failed to connect database")?;
    db::migrate(&db).await.context("failed to run migrations")?;
    db::seed_default_admin(&db, config)
        .await
        .context("failed to seed admin user")?;
    db::seed_default_rbac(&db).await.context("failed to seed RBAC data")?;

    let state = AppState {
        auth_service: AuthService::new(db.clone(), config.clone()),
        rbac_service: RbacService::new(db),
    };

    Ok(Router::new()
        .route("/api/health", get(health::health))
        .route("/api/auth/login", post(auth::login))
        .route("/api/auth/me", get(auth::me))
        .route("/api/auth/logout", post(auth::logout))
        .route("/api/users", get(rbac::list_users).post(rbac::create_user))
        .route("/api/roles", get(rbac::list_roles).post(rbac::create_role))
        .route("/api/menus", get(rbac::list_menus).post(rbac::create_menu))
        .route("/api/users/{user_id}/roles", post(rbac::assign_user_roles))
        .route("/api/roles/{role_id}/menus", post(rbac::assign_role_menus))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state))
}
