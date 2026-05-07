use std::env;

use anyhow::Result;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub bind_address: String,
    pub database_url: String,
    pub jwt_secret: String,
    pub default_admin_username: String,
    pub default_admin_password: String,
    pub default_admin_display_name: String,
}

impl AppConfig {
    pub fn from_env() -> Result<Self> {
        let bind_address =
            env::var("BIND_ADDRESS").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| default_sqlite_url().unwrap_or_else(default_sqlite_fallback));
        let jwt_secret = env::var("JWT_SECRET").unwrap_or_else(|_| {
            "replace-this-in-production-with-a-long-random-secret".to_string()
        });
        let default_admin_username =
            env::var("DEFAULT_ADMIN_USERNAME").unwrap_or_else(|_| "admin".to_string());
        let default_admin_password =
            env::var("DEFAULT_ADMIN_PASSWORD").unwrap_or_else(|_| "123456".to_string());
        let default_admin_display_name =
            env::var("DEFAULT_ADMIN_DISPLAY_NAME").unwrap_or_else(|_| "系统管理员".to_string());

        anyhow::ensure!(
            !jwt_secret.trim().is_empty(),
            "JWT_SECRET must not be empty"
        );

        Ok(Self {
            bind_address,
            database_url,
            jwt_secret,
            default_admin_username,
            default_admin_password,
            default_admin_display_name,
        })
    }
}

fn default_sqlite_url() -> Option<String> {
    let cwd = env::current_dir().ok()?;
    Some(format!(
        "sqlite://{}?mode=rwc",
        cwd.join("data").join("app.db").display()
    ))
}

fn default_sqlite_fallback() -> String {
    "sqlite://backend/data/app.db?mode=rwc".to_string()
}
