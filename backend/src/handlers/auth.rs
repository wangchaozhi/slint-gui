use axum::{
    extract::State,
    http::header,
    Json,
};

use crate::{
    app::AppState,
    dto::auth::{BasicResponse, LoginRequest, LoginResponse, MeResponse},
    error::AppError,
};

pub async fn login(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let session = state.auth_service.login(payload).await?;

    Ok(Json(LoginResponse {
        message: format!("登录成功，欢迎回来：{}", session.display_name),
        data: crate::dto::auth::SessionData {
            token: session.token,
            username: session.username,
            display_name: session.display_name,
            expires_at: session.expires_at,
            role_codes: session.role_codes,
            permission_codes: session.permission_codes,
            is_admin: session.is_admin,
        },
    }))
}

pub async fn me(
    State(state): State<AppState>,
    headers: axum::http::HeaderMap,
) -> Result<Json<MeResponse>, AppError> {
    let token = bearer_token(&headers)?;
    let claims = state.auth_service.verify_token(token)?;
    let me = state.auth_service.get_me(claims.sub).await?;

    Ok(Json(MeResponse {
        message: "获取当前用户成功".to_string(),
        data: crate::dto::auth::MeData {
            user_id: me.id,
            username: me.username,
            display_name: me.display_name,
            expires_at: claims.exp,
            role_codes: me.role_codes,
            permission_codes: me.permission_codes,
            is_admin: me.is_admin,
        },
    }))
}

pub async fn logout() -> Json<BasicResponse> {
    Json(BasicResponse {
        message: "已退出登录；如果你使用的是 JWT，请在客户端删除令牌".to_string(),
    })
}

pub fn bearer_token(headers: &axum::http::HeaderMap) -> Result<&str, AppError> {
    let value = headers
        .get(header::AUTHORIZATION)
        .ok_or_else(|| AppError::Unauthorized("缺少 Authorization 请求头".to_string()))?;
    let text = value
        .to_str()
        .map_err(|_| AppError::Unauthorized("Authorization 请求头格式不正确".to_string()))?;

    text.strip_prefix("Bearer ")
        .ok_or_else(|| AppError::Unauthorized("Authorization 需要使用 Bearer Token".to_string()))
}
