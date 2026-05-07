use std::{fs, path::Path};

use anyhow::{Context, Result};
use chrono::Utc;
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectOptions, Database, DatabaseConnection, EntityTrait,
    QueryFilter, Set,
};
use sea_orm_migration::MigratorTrait;

use crate::{
    config::AppConfig,
    entities::{menu, role, role_menu, user, user_role},
    migration::Migrator,
    services::auth_service,
};

pub async fn connect(config: &AppConfig) -> Result<DatabaseConnection> {
    ensure_sqlite_parent_exists(&config.database_url)?;

    let mut options = ConnectOptions::new(config.database_url.clone());
    options.sqlx_logging(false);

    Database::connect(options)
        .await
        .with_context(|| format!("failed to connect to {}", config.database_url))
}

pub async fn migrate(db: &DatabaseConnection) -> Result<()> {
    Migrator::up(db, None).await.context("migration execution failed")
}

pub async fn seed_default_admin(db: &DatabaseConnection, config: &AppConfig) -> Result<()> {
    let existing = user::Entity::find()
        .filter(user::Column::Username.eq(config.default_admin_username.clone()))
        .one(db)
        .await
        .context("failed to query default admin")?;

    if existing.is_some() {
        return Ok(());
    }

    let password_hash = auth_service::hash_password(&config.default_admin_password)
        .context("failed to hash default admin password")?;

    let admin = user::ActiveModel {
        username: Set(config.default_admin_username.clone()),
        password_hash: Set(password_hash),
        display_name: Set(config.default_admin_display_name.clone()),
        created_at: Set(Utc::now()),
        updated_at: Set(Utc::now()),
        ..Default::default()
    };

    admin
        .insert(db)
        .await
        .context("failed to insert default admin user")?;

    tracing::info!("seeded default admin user");
    Ok(())
}

pub async fn seed_default_rbac(db: &DatabaseConnection) -> Result<()> {
    let admin_role = role::Entity::find()
        .filter(role::Column::Code.eq("admin"))
        .one(db)
        .await
        .context("failed to query admin role")?;

    let admin_role_id = match admin_role {
        Some(role) => role.id,
        None => {
            let role = role::ActiveModel {
                name: Set("管理员".to_string()),
                code: Set("admin".to_string()),
                description: Set(Some("系统默认管理员角色".to_string())),
                created_at: Set(Utc::now()),
                updated_at: Set(Utc::now()),
                ..Default::default()
            }
            .insert(db)
            .await
            .context("failed to insert admin role")?;
            role.id
        }
    };

    let admin_user = user::Entity::find()
        .filter(user::Column::Username.eq("admin"))
        .one(db)
        .await
        .context("failed to query admin user for role binding")?;

    if let Some(admin_user) = admin_user {
        let exists = user_role::Entity::find()
            .filter(user_role::Column::UserId.eq(admin_user.id))
            .filter(user_role::Column::RoleId.eq(admin_role_id))
            .one(db)
            .await
            .context("failed to query user role binding")?;

        if exists.is_none() {
            user_role::ActiveModel {
                user_id: Set(admin_user.id),
                role_id: Set(admin_role_id),
                created_at: Set(Utc::now()),
                ..Default::default()
            }
            .insert(db)
            .await
            .context("failed to insert user role binding")?;
        }
    }

    let default_menus = [
        ("工作台", "dashboard", "/dashboard", "LayoutDashboard", 1),
        ("用户管理", "users", "/users", "Users", 2),
        ("角色管理", "roles", "/roles", "ShieldCheck", 3),
        ("菜单管理", "menus", "/menus", "MenuSquare", 4),
    ];

    for (name, code, path, icon, sort_order) in default_menus {
        let model = menu::Entity::find()
            .filter(menu::Column::Code.eq(code))
            .one(db)
            .await
            .with_context(|| format!("failed to query menu {code}"))?;

        let menu_id = match model {
            Some(menu) => menu.id,
            None => {
                let menu = menu::ActiveModel {
                    parent_id: Set(None),
                    name: Set(name.to_string()),
                    code: Set(code.to_string()),
                    path: Set(path.to_string()),
                    icon: Set(Some(icon.to_string())),
                    sort_order: Set(sort_order),
                    created_at: Set(Utc::now()),
                    updated_at: Set(Utc::now()),
                    ..Default::default()
                }
                .insert(db)
                .await
                .with_context(|| format!("failed to insert menu {code}"))?;
                menu.id
            }
        };

        let exists = role_menu::Entity::find()
            .filter(role_menu::Column::RoleId.eq(admin_role_id))
            .filter(role_menu::Column::MenuId.eq(menu_id))
            .one(db)
            .await
            .with_context(|| format!("failed to query role-menu binding for {code}"))?;

        if exists.is_none() {
            role_menu::ActiveModel {
                role_id: Set(admin_role_id),
                menu_id: Set(menu_id),
                created_at: Set(Utc::now()),
                ..Default::default()
            }
            .insert(db)
            .await
            .with_context(|| format!("failed to insert role-menu binding for {code}"))?;
        }
    }

    Ok(())
}

fn ensure_sqlite_parent_exists(database_url: &str) -> Result<()> {
    let Some(path) = sqlite_path_from_url(database_url) else {
        return Ok(());
    };

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .with_context(|| format!("failed to create database directory {}", parent.display()))?;
    }

    Ok(())
}

fn sqlite_path_from_url(database_url: &str) -> Option<&Path> {
    let raw = database_url.strip_prefix("sqlite://")?;
    let path_only = raw.split('?').next()?;
    Some(Path::new(path_only))
}
