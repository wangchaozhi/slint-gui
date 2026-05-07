use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use rand_core::OsRng;
use sea_orm::{ColumnTrait, DatabaseConnection, EntityTrait, QueryFilter};
use serde::{Deserialize, Serialize};

use crate::{
    config::AppConfig,
    dto::auth::LoginRequest,
    entities::{role, user, user_role},
    error::AppError,
};

#[derive(Clone)]
pub struct AuthService {
    db: DatabaseConnection,
    config: AppConfig,
}

#[derive(Debug)]
pub struct AuthSession {
    pub token: String,
    pub username: String,
    pub display_name: String,
    pub expires_at: i64,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
}

#[derive(Debug)]
pub struct CurrentUser {
    pub id: i32,
    pub username: String,
    pub display_name: String,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthClaims {
    pub sub: i32,
    pub username: String,
    pub display_name: String,
    pub role_codes: Vec<String>,
    pub permission_codes: Vec<String>,
    pub is_admin: bool,
    pub exp: i64,
    pub iat: i64,
    pub jti: String,
}

impl AuthService {
    pub fn new(db: DatabaseConnection, config: AppConfig) -> Self {
        Self { db, config }
    }

    pub async fn login(&self, payload: LoginRequest) -> Result<AuthSession, AppError> {
        let username = payload.username.trim();
        let password = payload.password.trim();

        if username.is_empty() {
            return Err(AppError::BadRequest("账号不能为空".to_string()));
        }

        if password.is_empty() {
            return Err(AppError::BadRequest("密码不能为空".to_string()));
        }

        let user = user::Entity::find()
            .filter(user::Column::Username.eq(username))
            .one(&self.db)
            .await
            .map_err(|error| internal_error("查询用户失败", error))?
            .ok_or_else(|| AppError::Unauthorized("账号或密码错误".to_string()))?;

        verify_password(&user.password_hash, password)
            .map_err(|_| AppError::Unauthorized("账号或密码错误".to_string()))?;

        let role_codes = self.get_role_codes_for_user(user.id).await?;
        let is_admin = role_codes.iter().any(|code| code == "admin");
        let permission_codes = permission_codes_from_roles(&role_codes);

        let expires_at = Utc::now()
            + if payload.remember_me {
                Duration::days(7)
            } else {
                Duration::hours(12)
            };

        let claims = AuthClaims {
            sub: user.id,
            username: user.username.clone(),
            display_name: user.display_name.clone(),
            role_codes: role_codes.clone(),
            permission_codes: permission_codes.clone(),
            is_admin,
            exp: expires_at.timestamp(),
            iat: Utc::now().timestamp(),
            jti: uuid::Uuid::new_v4().to_string(),
        };

        let token = encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(self.config.jwt_secret.as_bytes()),
        )
        .map_err(|error| internal_error("签发令牌失败", error))?;

        Ok(AuthSession {
            token,
            username: user.username,
            display_name: user.display_name,
            expires_at: claims.exp,
            role_codes,
            permission_codes,
            is_admin,
        })
    }

    pub fn verify_token(&self, token: &str) -> Result<AuthClaims, AppError> {
        let data = decode::<AuthClaims>(
            token,
            &DecodingKey::from_secret(self.config.jwt_secret.as_bytes()),
            &Validation::default(),
        )
        .map_err(|_| AppError::Unauthorized("登录令牌无效或已过期".to_string()))?;

        Ok(data.claims)
    }

    pub async fn get_me(&self, user_id: i32) -> Result<CurrentUser, AppError> {
        let user = user::Entity::find_by_id(user_id)
            .one(&self.db)
            .await
            .map_err(|error| internal_error("查询当前用户失败", error))?
            .ok_or_else(|| AppError::Unauthorized("用户不存在或会话已失效".to_string()))?;

        let role_codes = self.get_role_codes_for_user(user.id).await?;
        let is_admin = role_codes.iter().any(|code| code == "admin");
        let permission_codes = permission_codes_from_roles(&role_codes);

        Ok(CurrentUser {
            id: user.id,
            username: user.username,
            display_name: user.display_name,
            role_codes,
            permission_codes,
            is_admin,
        })
    }

    async fn get_role_codes_for_user(&self, user_id: i32) -> Result<Vec<String>, AppError> {
        let bindings = user_role::Entity::find()
            .filter(user_role::Column::UserId.eq(user_id))
            .all(&self.db)
            .await
            .map_err(|error| internal_error("查询用户角色关系失败", error))?;

        let mut role_codes = Vec::new();
        for binding in bindings {
            if let Some(role) = role::Entity::find_by_id(binding.role_id)
                .one(&self.db)
                .await
                .map_err(|error| internal_error("查询角色信息失败", error))?
            {
                role_codes.push(role.code);
            }
        }
        role_codes.sort();
        role_codes.dedup();
        Ok(role_codes)
    }
}

fn permission_codes_from_roles(role_codes: &[String]) -> Vec<String> {
    let mut permissions = Vec::new();

    for role_code in role_codes {
        match role_code.as_str() {
            "admin" => permissions.extend([
                "admin:refresh",
                "user:view",
                "user:create",
                "user:assign-role",
                "role:view",
                "role:create",
                "role:assign-menu",
                "menu:view",
                "menu:create",
            ]),
            "operator" => permissions.extend([
                "user:view",
                "role:view",
                "menu:view",
                "admin:refresh",
            ]),
            "auditor" => permissions.extend(["user:view", "role:view", "menu:view"]),
            _ => {}
        }
    }

    permissions.sort();
    permissions.dedup();
    permissions.into_iter().map(str::to_string).collect()
}

pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|error| anyhow::anyhow!("failed to hash password: {error}"))
}

fn verify_password(password_hash: &str, password: &str) -> anyhow::Result<()> {
    let parsed_hash = PasswordHash::new(password_hash)
        .map_err(|error| anyhow::anyhow!("failed to parse password hash: {error}"))?;
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|error| anyhow::anyhow!("password verification failed: {error}"))
}

fn internal_error(context: &'static str, error: impl std::fmt::Display) -> AppError {
    tracing::error!("{context}: {error}");
    AppError::Internal("服务器内部错误，请稍后重试".to_string())
}
